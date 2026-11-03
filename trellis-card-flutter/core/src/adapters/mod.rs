pub mod mini_trellis;
pub mod trellis;

use crate::contract::{Anomaly, ArtifactKind, Counts, Ecosystem, MemoryArtifact, WorkItem};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Debug, Clone, Default)]
pub struct Collected {
    pub work_items: Vec<WorkItem>,
    pub artifacts: Vec<MemoryArtifact>,
    pub anomalies: Vec<Anomaly>,
    pub counts: Counts,
    pub last_activity: Option<String>,
}

impl Collected {
    pub fn merge(&mut self, other: Collected) {
        self.work_items.extend(other.work_items);
        self.artifacts.extend(other.artifacts);
        self.anomalies.extend(other.anomalies);
        self.counts.tasks_active += other.counts.tasks_active;
        self.counts.tasks_archived += other.counts.tasks_archived;
        self.counts.specs += other.counts.specs;
        self.counts.research += other.counts.research;
        self.counts.journals += other.counts.journals;
        self.last_activity = max_time(self.last_activity.take(), other.last_activity);
    }
}

pub fn max_time(a: Option<String>, b: Option<String>) -> Option<String> {
    match (a, b) {
        (Some(x), Some(y)) => Some(if x >= y { x } else { y }),
        (Some(x), None) => Some(x),
        (None, y) => y,
    }
}

pub struct Detection {
    pub ecosystem: Ecosystem,
    pub confidence: f32,
}

pub fn detect(root: &Path) -> Detection {
    let t = root.join(".trellis");
    let has_tasks = t.join("tasks").is_dir();
    let has_workflow = t.join("workflow.md").is_file();
    let has_research = t.join("research").is_dir();
    let has_spec = t.join("spec").is_dir();
    let has_workspace = t.join("workspace").is_dir();
    let agents_marker = std::fs::read_to_string(root.join("AGENTS.md"))
        .map(|s| s.contains("mini-trellis"))
        .unwrap_or(false);

    let trellis = has_tasks || (has_workflow && !has_research);
    let mini = has_research || agents_marker;

    let (ecosystem, confidence) = match (trellis, mini) {
        (true, true) => (Ecosystem::Both, 1.0),
        (true, false) => (Ecosystem::Trellis, 1.0),
        (false, true) => (Ecosystem::MiniTrellis, 1.0),
        (false, false) if has_spec => (Ecosystem::MiniTrellis, 0.55),
        (false, false) if has_workspace => (Ecosystem::MiniTrellis, 0.35),
        _ => (Ecosystem::Unknown, 0.2),
    };

    Detection {
        ecosystem,
        confidence,
    }
}

pub fn collect(root: &Path, ecosystem: Ecosystem) -> Collected {
    let mut out = Collected::default();
    match ecosystem {
        Ecosystem::Trellis => out.merge(trellis::collect(root)),
        Ecosystem::MiniTrellis => out.merge(mini_trellis::collect(root)),
        Ecosystem::Both => {
            out.merge(trellis::collect(root));
            out.merge(mini_trellis::collect(root));
        }
        Ecosystem::Unknown => {}
    }
    out
}

pub(crate) fn artifact(
    root: &Path,
    file: &Path,
    kind: ArtifactKind,
    stable_prefix: &str,
    name: &str,
) -> Option<MemoryArtifact> {
    let meta = std::fs::metadata(file).ok()?;
    if !meta.is_file() {
        return None;
    }
    let rel = crate::util::relative_pointer_path(root, file);
    let id = format!("{stable_prefix}:{name}");
    Some(MemoryArtifact {
        id: id.clone(),
        kind,
        pointer: crate::contract::Pointer::new(id, rel),
        bytes: meta.len(),
        modified: meta.modified().ok().map(crate::util::system_time_rfc3339),
    })
}

pub(crate) fn walk_files(
    root: &Path,
    dir: &Path,
    predicate: impl Fn(&Path) -> bool,
) -> Vec<(PathBuf, SystemTime)> {
    let mut out = Vec::new();
    if !dir.is_dir() {
        return out;
    }
    for entry in walkdir::WalkDir::new(dir)
        .follow_links(false)
        .into_iter()
        .filter_map(Result::ok)
    {
        let path = entry.path();
        if !entry.file_type().is_file() || !predicate(path) {
            continue;
        }
        if let Ok(meta) = entry.metadata() {
            if let Ok(mtime) = meta.modified() {
                out.push((path.to_path_buf(), mtime));
            }
        }
    }
    let _ = root;
    out
}

pub(crate) fn latest_time(items: &[(PathBuf, SystemTime)]) -> Option<String> {
    items
        .iter()
        .map(|(_, t)| *t)
        .max()
        .map(crate::util::system_time_rfc3339)
}
