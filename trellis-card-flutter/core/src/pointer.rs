use crate::contract::{MemoryArtifact, Pointer, ProjectDetail};
use anyhow::{Context, Result};
use std::path::Path;

pub fn find_artifact<'a>(detail: &'a ProjectDetail, stable_id: &str) -> Option<&'a MemoryArtifact> {
    detail
        .artifacts
        .iter()
        .chain(detail.work_items.iter().flat_map(|w| w.artifacts.iter()))
        .find(|a| a.id == stable_id)
}

/// Read a bounded excerpt for a pointer.
///
/// With an anchor, returns `context_lines` around the matching line; without one,
/// returns the first `context_lines` lines.
pub fn excerpt(root: &Path, pointer: &Pointer, context_lines: usize) -> Result<String> {
    let path = root.join(&pointer.path);
    let bytes = std::fs::read(&path).with_context(|| format!("读取失败：{}", path.display()))?;
    let Ok(text) = String::from_utf8(bytes) else {
        return Ok(String::new());
    };
    let lines: Vec<&str> = text.lines().collect();
    if lines.is_empty() {
        return Ok(String::new());
    }
    if let Some(anchor) = &pointer.anchor {
        let needle = anchor.to_lowercase();
        if let Some(idx) = lines
            .iter()
            .position(|l| l.to_lowercase().contains(&needle))
        {
            let start = idx.saturating_sub(context_lines);
            let end = (idx + context_lines + 1).min(lines.len());
            return Ok(lines[start..end].join("\n"));
        }
    }
    let end = context_lines.max(1).min(lines.len());
    Ok(lines[..end].join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn anchor_returns_window_around_match() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(
            tmp.path().join("a.md"),
            "# Title\n\n## Requirements\n\n- one\n- two\n\n## Other\n",
        )
        .unwrap();
        let p = Pointer::new("x", "a.md").with_anchor("Requirements");
        let out = excerpt(tmp.path(), &p, 3).unwrap();
        assert!(out.contains("Requirements"));
        assert!(out.contains("- one"));
        assert!(!out.contains("## Other"));
    }

    #[test]
    fn missing_anchor_falls_back_to_head() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("a.md"), "l1\nl2\nl3\n").unwrap();
        let p = Pointer::new("x", "a.md").with_anchor("nope");
        assert_eq!(excerpt(tmp.path(), &p, 2).unwrap(), "l1\nl2");
    }
}
