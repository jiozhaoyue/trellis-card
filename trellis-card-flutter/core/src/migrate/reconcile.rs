use crate::migrate::manifest::{FileHashes, Manifest, ManifestEntry};
use crate::migrate::snapshot::{read_pre, restore_pre};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RevertPlan {
    pub restore: Vec<String>,
    pub delete: Vec<String>,
    #[serde(default)]
    pub conflicts: Vec<String>,
    pub keep: Vec<String>,
    /// Files created after the migration that are not in the manifest; kept in place.
    #[serde(default)]
    pub new_knowledge: Vec<String>,
}

impl RevertPlan {
    pub fn is_empty(&self) -> bool {
        self.restore.is_empty()
            && self.delete.is_empty()
            && self.conflicts.is_empty()
            && self.new_knowledge.is_empty()
    }
}

pub fn compute(manifest: &Manifest, current: &HashMap<String, FileHashes>) -> RevertPlan {
    let mut plan = RevertPlan::default();

    for entry in &manifest.entries {
        let now = current.get(&entry.path);
        match (&entry.pre, now) {
            (Some(pre), Some(cur)) if cur.hash == pre.hash => {
                plan.keep.push(entry.path.clone());
            }
            (Some(_), Some(cur)) => {
                if let Some(post) = &entry.post {
                    if cur.hash == post.hash {
                        plan.restore.push(entry.path.clone());
                    } else {
                        plan.conflicts.push(entry.path.clone());
                    }
                } else {
                    plan.conflicts.push(entry.path.clone());
                }
            }
            (Some(_), None) => {
                plan.restore.push(entry.path.clone());
            }
            (None, Some(cur)) => {
                if let Some(post) = &entry.post {
                    if cur.hash == post.hash {
                        plan.delete.push(entry.path.clone());
                    } else {
                        plan.conflicts.push(entry.path.clone());
                    }
                } else {
                    plan.conflicts.push(entry.path.clone());
                }
            }
            (None, None) => {}
        }
    }

    let known: std::collections::HashSet<&str> =
        manifest.entries.iter().map(|e| e.path.as_str()).collect();
    for path in current.keys() {
        if !known.contains(path.as_str()) {
            plan.new_knowledge.push(path.clone());
        }
    }

    plan.restore.sort();
    plan.delete.sort();
    plan.conflicts.sort();
    plan.new_knowledge.sort();
    plan
}

pub fn apply(
    migration_dir: &Path,
    project_root: &Path,
    manifest: &Manifest,
    plan: &RevertPlan,
) -> Result<Vec<String>> {
    let mut conflicts = Vec::new();
    let by_path: HashMap<&str, &ManifestEntry> = manifest
        .entries
        .iter()
        .map(|e| (e.path.as_str(), e))
        .collect();

    for rel in &plan.conflicts {
        let current = project_root.join(rel);
        if current.is_file() {
            let target = migration_dir.join("conflicts").join(rel);
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::rename(&current, &target)
                .or_else(|_| {
                    std::fs::copy(&current, &target).and_then(|_| std::fs::remove_file(&current))
                })
                .with_context(|| format!("保全冲突文件失败：{rel}"))?;
            conflicts.push(rel.clone());
        }
        if by_path
            .get(rel.as_str())
            .and_then(|e| e.pre.as_ref())
            .is_some()
        {
            restore_pre(migration_dir, project_root, rel)?;
        }
    }

    for rel in &plan.restore {
        // Guard: only restore files that actually exist in the snapshot.
        let _ = read_pre(migration_dir, rel)?;
        restore_pre(migration_dir, project_root, rel)?;
    }

    for rel in &plan.delete {
        let path = project_root.join(rel);
        if path.is_file() {
            std::fs::remove_file(&path)
                .with_context(|| format!("删除迁移后新建文件失败：{rel}"))?;
            prune_empty_parents(project_root, &path);
        }
    }

    Ok(conflicts)
}

fn prune_empty_parents(root: &Path, file: &Path) {
    let mut dir = file.parent().map(Path::to_path_buf);
    while let Some(d) = dir {
        if d == root || !d.starts_with(root) {
            break;
        }
        match std::fs::read_dir(&d) {
            Ok(mut entries) => {
                if entries.next().is_some() {
                    break;
                }
            }
            Err(_) => break,
        }
        if std::fs::remove_dir(&d).is_err() {
            break;
        }
        dir = d.parent().map(Path::to_path_buf);
    }
}

pub fn write_report(migration_dir: &Path, name: &str, value: &impl Serialize) -> Result<()> {
    let dir = migration_dir.join("reports");
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(format!("{name}.json"));
    std::fs::write(path, serde_json::to_string_pretty(value)?)?;
    Ok(())
}

pub fn conflicts_dir(migration_dir: &Path) -> PathBuf {
    migration_dir.join("conflicts")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migrate::manifest::FileKind;

    fn h(hash: &str) -> FileHashes {
        FileHashes {
            hash: hash.to_string(),
            size: 1,
            mode: 0o644,
        }
    }

    fn entry(path: &str, pre: Option<&str>, post: Option<&str>) -> ManifestEntry {
        ManifestEntry {
            path: path.to_string(),
            kind: FileKind::File,
            pre: pre.map(h),
            post: post.map(h),
            action: String::new(),
        }
    }

    fn manifest(entries: Vec<ManifestEntry>) -> Manifest {
        Manifest {
            schema_version: 1,
            migration_id: "m".into(),
            project_id: "p".into(),
            project_path: "p".into(),
            created_at: String::new(),
            tool: Default::default(),
            git: Default::default(),
            state: "applied".into(),
            dry_run_hash: String::new(),
            entries,
            tasks: Default::default(),
            conflicts: vec![],
            excluded_sensitive: 0,
            kept_after_revert: vec![],
        }
    }

    fn current(pairs: &[(&str, &str)]) -> HashMap<String, FileHashes> {
        pairs
            .iter()
            .map(|(p, hash)| (p.to_string(), h(hash)))
            .collect()
    }

    #[test]
    fn covers_all_three_way_branches() {
        let m = manifest(vec![
            entry("unchanged", Some("a"), Some("a")),
            entry("restored", Some("b"), Some("b2")),
            entry("conflict-edit", Some("c"), Some("c2")),
            entry("deleted-by-migrate", Some("d"), None),
            entry("created-unmodified", None, Some("e")),
            entry("created-modified", None, Some("f")),
        ]);
        let cur = current(&[
            ("unchanged", "a"),
            ("restored", "b2"),
            ("conflict-edit", "c9"),
            ("created-unmodified", "e"),
            ("created-modified", "f9"),
            ("brand-new", "x"),
        ]);
        let plan = compute(&m, &cur);
        assert_eq!(plan.keep, vec!["unchanged"]);
        assert_eq!(plan.restore, vec!["deleted-by-migrate", "restored"]);
        assert_eq!(plan.delete, vec!["created-unmodified"]);
        assert_eq!(plan.conflicts, vec!["conflict-edit", "created-modified"]);
        assert_eq!(plan.new_knowledge, vec!["brand-new"]);
    }
}
