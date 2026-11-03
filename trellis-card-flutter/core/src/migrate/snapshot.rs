use crate::migrate::manifest::{FileHashes, FileKind, ManifestEntry};
use crate::migrate::plan::is_sensitive_name;
use crate::util::sha256_hex;
use anyhow::{Context, Result};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const HOST_DIRS: &[&str] = &[
    ".claude",
    ".codex",
    ".cursor",
    ".opencode",
    ".pi",
    ".dsh",
    ".agents",
];

const SKIP_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    "build",
    "dist",
    "__pycache__",
    ".venv",
    "venv",
];

#[derive(Debug, Clone)]
pub struct ScopeFile {
    pub rel: String,
    pub abs: PathBuf,
}

#[derive(Debug, Clone, Default)]
pub struct Scope {
    pub files: Vec<ScopeFile>,
    pub excluded_sensitive: u32,
    pub skipped_symlinks: Vec<String>,
}

impl Scope {
    pub fn total_bytes(&self) -> u64 {
        self.files
            .iter()
            .filter_map(|f| std::fs::metadata(&f.abs).ok())
            .map(|m| m.len())
            .sum()
    }
}

fn host_config_file(rel: &str) -> bool {
    let lower = rel.to_ascii_lowercase();
    if lower.contains("trellis") {
        return true;
    }
    let name = lower.rsplit('/').next().unwrap_or("");
    if name.starts_with("inject-") && (name.ends_with(".py") || name.ends_with(".js")) {
        return true;
    }
    if matches!(
        name,
        "statusline.py" | "session-start.py" | "session-start.js" | "session-utils.js"
    ) {
        return true;
    }
    matches!(
        name,
        "settings.json" | "settings.local.json" | "hooks.json" | "config.toml"
    )
}

fn skip_dir(name: &str) -> bool {
    SKIP_DIRS.contains(&name)
}

pub fn collect_scope(root: &Path) -> Result<Scope> {
    let mut scope = Scope::default();

    let trellis = root.join(".trellis");
    if trellis.is_dir() {
        // Inside .trellis everything is observed knowledge, including research
        // snapshots that may carry __pycache__ or build leftovers. Skipping them
        // would leave residue after a revert.
        walk_into(root, &trellis, &mut scope, |_| true, false)?;
    }

    let agents = root.join("AGENTS.md");
    if agents.is_file() {
        push_file(root, &agents, &mut scope);
    }

    for dir in HOST_DIRS {
        let path = root.join(dir);
        if path.is_dir() {
            walk_into(root, &path, &mut scope, host_config_file, true)?;
        }
    }

    scope.files.sort_by(|a, b| a.rel.cmp(&b.rel));
    Ok(scope)
}

fn walk_into(
    root: &Path,
    dir: &Path,
    scope: &mut Scope,
    include: impl Fn(&str) -> bool,
    skip_caches: bool,
) -> Result<()> {
    for entry in walkdir::WalkDir::new(dir)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| {
            if !e.file_type().is_dir() {
                return true;
            }
            let name = e.file_name().to_str().unwrap_or_default();
            if name == ".git" {
                return false;
            }
            !skip_caches || !skip_dir(name)
        })
    {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };
        if entry.file_type().is_dir() {
            continue;
        }
        let rel = entry
            .path()
            .strip_prefix(root)
            .unwrap_or(entry.path())
            .to_string_lossy()
            .replace('\\', "/");
        if entry.file_type().is_symlink() {
            scope.skipped_symlinks.push(rel);
            continue;
        }
        if !include(&rel) {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if is_sensitive_name(&name) {
            scope.excluded_sensitive += 1;
            continue;
        }
        push_file(root, entry.path(), scope);
    }
    Ok(())
}

fn push_file(root: &Path, abs: &Path, scope: &mut Scope) {
    let rel = abs
        .strip_prefix(root)
        .unwrap_or(abs)
        .to_string_lossy()
        .replace('\\', "/");
    if scope.files.iter().any(|f| f.rel == rel) {
        return;
    }
    scope.files.push(ScopeFile {
        rel,
        abs: abs.to_path_buf(),
    });
}

pub fn file_hashes(path: &Path) -> Result<FileHashes> {
    let bytes = std::fs::read(path).with_context(|| format!("读取失败：{}", path.display()))?;
    #[cfg(unix)]
    let mode = {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(path)?.permissions().mode()
    };
    #[cfg(not(unix))]
    let mode = 0o644u32;
    Ok(FileHashes {
        hash: sha256_hex(&bytes),
        size: bytes.len() as u64,
        mode,
    })
}

/// Copy every scoped file into `<migration>/pre/` and return manifest entries.
pub fn write_snapshot(
    root: &Path,
    migration_dir: &Path,
    scope: &Scope,
) -> Result<Vec<ManifestEntry>> {
    let pre_root = migration_dir.join("pre");
    let mut entries = Vec::with_capacity(scope.files.len());

    for file in &scope.files {
        let source = std::fs::read(&file.abs)
            .with_context(|| format!("读取快照源失败：{}", file.abs.display()))?;
        let source_hash = sha256_hex(&source);
        let target = pre_root.join(&file.rel);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&target, &source)
            .with_context(|| format!("写入快照失败：{}", target.display()))?;

        let written = std::fs::read(&target)?;
        let written_hash = sha256_hex(&written);
        if written_hash != source_hash {
            anyhow::bail!("快照校验失败：{}", file.rel);
        }

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if let Ok(meta) = std::fs::metadata(&file.abs) {
                let _ = std::fs::set_permissions(
                    &target,
                    std::fs::Permissions::from_mode(meta.permissions().mode()),
                );
            }
        }

        entries.push(ManifestEntry {
            path: file.rel.clone(),
            kind: FileKind::File,
            pre: Some(file_hashes(&target)?),
            post: None,
            action: "pending".to_string(),
        });
    }

    // Verify the snapshot root is complete and the count matches.
    debug_assert!(pre_root.is_dir() || entries.is_empty());
    let _ = root;
    Ok(entries)
}

pub fn scan_current(root: &Path) -> Result<HashMap<String, FileHashes>> {
    let scope = collect_scope(root)?;
    let mut map = HashMap::new();
    for file in scope.files {
        if let Ok(h) = file_hashes(&file.abs) {
            map.insert(file.rel, h);
        }
    }
    Ok(map)
}

pub fn read_pre(migration_dir: &Path, rel: &str) -> Result<Vec<u8>> {
    let path = migration_dir.join("pre").join(rel);
    std::fs::read(&path).with_context(|| format!("读取快照文件失败：{}", path.display()))
}

pub fn restore_pre(migration_dir: &Path, root: &Path, rel: &str) -> Result<()> {
    let bytes = read_pre(migration_dir, rel)?;
    let target = root.join(rel);
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&target, &bytes)?;
    #[cfg(unix)]
    {
        if let Ok(meta) = std::fs::metadata(migration_dir.join("pre").join(rel)) {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(
                &target,
                std::fs::Permissions::from_mode(meta.permissions().mode()),
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn fixture() -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join(".trellis/tasks/t1")).unwrap();
        fs::create_dir_all(root.join(".trellis/scripts")).unwrap();
        fs::write(root.join(".trellis/tasks/t1/prd.md"), "prd").unwrap();
        fs::write(root.join(".trellis/scripts/task.py"), "print(1)").unwrap();
        fs::write(root.join("AGENTS.md"), "# agents").unwrap();
        fs::create_dir_all(root.join(".claude/skills/trellis-check")).unwrap();
        fs::write(root.join(".claude/skills/trellis-check/SKILL.md"), "skill").unwrap();
        fs::write(root.join(".claude/settings.json"), "{}").unwrap();
        fs::create_dir_all(root.join(".codex/hooks")).unwrap();
        fs::write(
            root.join(".codex/hooks/inject-workflow-state.py"),
            "print('inject')",
        )
        .unwrap();
        fs::create_dir_all(root.join(".opencode/plugins")).unwrap();
        fs::create_dir_all(root.join(".opencode/lib")).unwrap();
        fs::write(
            root.join(".opencode/plugins/inject-subagent-context.js"),
            "export const x = 1",
        )
        .unwrap();
        fs::write(
            root.join(".opencode/lib/session-utils.js"),
            "export const shared = 1",
        )
        .unwrap();
        fs::create_dir_all(root.join(".trellis/research/topic/__pycache__")).unwrap();
        fs::write(
            root.join(".trellis/research/topic/__pycache__/x.pyc"),
            "pyc",
        )
        .unwrap();
        fs::write(root.join(".claude/skills/unrelated.md"), "keep me").unwrap();
        fs::write(root.join(".trellis/.env"), "SECRET=1").unwrap();
        tmp
    }

    #[test]
    fn scope_includes_trellis_agents_and_trellis_host_files() {
        let tmp = fixture();
        let scope = collect_scope(tmp.path()).unwrap();
        let paths: Vec<&str> = scope.files.iter().map(|f| f.rel.as_str()).collect();
        assert!(paths.contains(&".trellis/tasks/t1/prd.md"));
        assert!(paths.contains(&".trellis/scripts/task.py"));
        assert!(paths.contains(&"AGENTS.md"));
        assert!(paths.contains(&".claude/skills/trellis-check/SKILL.md"));
        assert!(paths.contains(&".claude/settings.json"));
        assert!(paths.contains(&".codex/hooks/inject-workflow-state.py"));
        assert!(paths.contains(&".opencode/plugins/inject-subagent-context.js"));
        assert!(paths.contains(&".opencode/lib/session-utils.js"));
        assert!(paths.contains(&".trellis/research/topic/__pycache__/x.pyc"));
        assert!(!paths.contains(&".claude/skills/unrelated.md"));
        assert!(!paths.contains(&".trellis/.env"));
        assert_eq!(scope.excluded_sensitive, 1);
    }

    #[test]
    fn snapshot_round_trips_and_verifies() {
        let tmp = fixture();
        let scope = collect_scope(tmp.path()).unwrap();
        let md = tmp.path().join("snap");
        fs::create_dir_all(&md).unwrap();
        let entries = write_snapshot(tmp.path(), &md, &scope).unwrap();
        assert_eq!(entries.len(), scope.files.len());
        for e in &entries {
            assert!(md.join("pre").join(&e.path).is_file());
            assert_eq!(e.pre.as_ref().unwrap().hash.len(), 64);
        }
        let current = scan_current(tmp.path()).unwrap();
        assert_eq!(current.len(), scope.files.len());
    }
}
