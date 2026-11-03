use super::{artifact, latest_time, walk_files, Collected};
use crate::contract::{Anomaly, AnomalyKind, ArtifactKind};
use std::path::Path;

pub fn collect(root: &Path) -> Collected {
    let mut out = Collected::default();
    let trellis = root.join(".trellis");

    let specs = walk_files(root, &trellis.join("spec"), |p| {
        p.extension().and_then(|e| e.to_str()) == Some("md")
    });
    for (file, _) in &specs {
        let rel = crate::util::relative_pointer_path(root, file);
        let name = rel
            .strip_prefix(".trellis/spec/")
            .unwrap_or(&rel)
            .to_string();
        if let Some(a) = artifact(root, file, ArtifactKind::Spec, "mini-trellis:spec", &name) {
            out.artifacts.push(a);
        }
    }
    out.counts.specs = specs.len() as u32;
    if out.counts.specs == 0 {
        out.anomalies.push(Anomaly {
            kind: AnomalyKind::EmptySpec,
            message: "mini-trellis 项目没有 spec 条目".to_string(),
            pointer: None,
        });
    }

    let research_dir = trellis.join("research");
    let research = walk_files(root, &research_dir, |p| {
        p.extension().and_then(|e| e.to_str()) == Some("md")
            && p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| !n.eq_ignore_ascii_case("README.md"))
                .unwrap_or(true)
    });
    for (file, _) in &research {
        let stem = file
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "note".to_string());
        if let Some(a) = artifact(
            root,
            file,
            ArtifactKind::Research,
            "mini-trellis:research",
            &stem,
        ) {
            out.artifacts.push(a);
        }
        if let Ok(text) = std::fs::read_to_string(file) {
            if let Some(fm) = frontmatter(&text) {
                if fm.iter().any(|(k, v)| k == "status" && v == "superseded") {
                    if let Some((_, target)) = fm.iter().find(|(k, _)| k == "superseded_by") {
                        let target_path = root.join(target);
                        if !target_path.is_file() {
                            out.anomalies.push(Anomaly {
                                kind: AnomalyKind::BrokenReference,
                                message: format!(
                                    "{} 指向的替代条目不存在：{target}",
                                    crate::util::relative_pointer_path(root, file)
                                ),
                                pointer: Some(crate::contract::Pointer::new(
                                    format!(
                                        "mini-trellis:research:{}",
                                        crate::util::relative_pointer_path(root, file)
                                    ),
                                    crate::util::relative_pointer_path(root, file),
                                )),
                            });
                        }
                    }
                }
            }
        }
    }
    out.counts.research = research.len() as u32;

    let journals = walk_files(root, &trellis.join("workspace"), |p| {
        p.file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.starts_with("journal") && n.ends_with(".md"))
            .unwrap_or(false)
    });
    for (file, _) in &journals {
        let rel = crate::util::relative_pointer_path(root, file);
        let name = rel
            .strip_prefix(".trellis/workspace/")
            .unwrap_or(&rel)
            .to_string();
        if let Some(a) = artifact(
            root,
            file,
            ArtifactKind::Journal,
            "mini-trellis:journal",
            &name,
        ) {
            out.artifacts.push(a);
        }
    }
    out.counts.journals = journals.len() as u32;

    let mut all = specs;
    all.extend(research);
    all.extend(journals);
    out.last_activity = latest_time(&all);
    out
}

/// Minimal YAML frontmatter reader: only flat `key: value` pairs.
pub fn frontmatter(text: &str) -> Option<Vec<(String, String)>> {
    let mut lines = text.lines();
    if lines.next()?.trim() != "---" {
        return None;
    }
    let mut out = Vec::new();
    for line in lines {
        let line = line.trim();
        if line == "---" {
            return Some(out);
        }
        if let Some((k, v)) = line.split_once(':') {
            out.push((k.trim().to_string(), v.trim().trim_matches('"').to_string()));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{collect, frontmatter};
    use crate::contract::AnomalyKind;
    use std::fs;

    #[test]
    fn parses_flat_frontmatter() {
        let fm = frontmatter(
            "---\nstatus: superseded\nsuperseded_by: .trellis/research/a.md\n---\nbody",
        )
        .unwrap();
        assert_eq!(fm[0], ("status".to_string(), "superseded".to_string()));
        assert_eq!(fm[1].0, "superseded_by");
    }

    #[test]
    fn rejects_missing_frontmatter() {
        assert!(frontmatter("no frontmatter").is_none());
    }

    #[test]
    fn collects_spec_research_and_journal() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join(".trellis/spec")).unwrap();
        fs::create_dir_all(tmp.path().join(".trellis/research")).unwrap();
        fs::create_dir_all(tmp.path().join(".trellis/workspace/dev")).unwrap();
        fs::write(tmp.path().join(".trellis/spec/index.md"), "# Spec\n").unwrap();
        fs::write(
            tmp.path().join(".trellis/research/retry.md"),
            "---\nstatus: current\n---\nretry cap is two\n",
        )
        .unwrap();
        fs::write(
            tmp.path().join(".trellis/workspace/dev/journal-1.md"),
            "did work\n",
        )
        .unwrap();

        let c = collect(tmp.path());
        assert_eq!(c.counts.specs, 1);
        assert_eq!(c.counts.research, 1);
        assert_eq!(c.counts.journals, 1);
        assert!(c.work_items.is_empty());
        assert!(c.anomalies.is_empty());
    }

    #[test]
    fn flags_broken_superseded_reference() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join(".trellis/research")).unwrap();
        fs::write(
            tmp.path().join(".trellis/research/old.md"),
            "---\nstatus: superseded\nsuperseded_by: .trellis/research/missing.md\n---\nold rule\n",
        )
        .unwrap();

        let c = collect(tmp.path());
        assert!(c
            .anomalies
            .iter()
            .any(|a| a.kind == AnomalyKind::BrokenReference));
    }
}
