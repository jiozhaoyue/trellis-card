use crate::contract::{Anomaly, MemoryArtifact, ProjectDetail, WorkItem};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkItemChange {
    pub id: String,
    pub from_status: String,
    pub to_status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChangeSet {
    pub project_id: String,
    pub work_items_added: Vec<String>,
    pub work_items_removed: Vec<String>,
    pub work_items_changed: Vec<WorkItemChange>,
    pub artifacts_added: Vec<String>,
    pub artifacts_removed: Vec<String>,
    pub artifacts_changed: Vec<String>,
    pub anomalies_added: Vec<String>,
    pub anomalies_removed: Vec<String>,
}

impl ChangeSet {
    pub fn is_empty(&self) -> bool {
        self.work_items_added.is_empty()
            && self.work_items_removed.is_empty()
            && self.work_items_changed.is_empty()
            && self.artifacts_added.is_empty()
            && self.artifacts_removed.is_empty()
            && self.artifacts_changed.is_empty()
            && self.anomalies_added.is_empty()
            && self.anomalies_removed.is_empty()
    }
}

pub fn diff_detail(prev: &ProjectDetail, curr: &ProjectDetail) -> ChangeSet {
    let mut out = ChangeSet {
        project_id: curr.summary.id.clone(),
        ..Default::default()
    };

    let prev_items: BTreeMap<&str, &WorkItem> =
        prev.work_items.iter().map(|w| (w.id.as_str(), w)).collect();
    let curr_items: BTreeMap<&str, &WorkItem> =
        curr.work_items.iter().map(|w| (w.id.as_str(), w)).collect();

    for id in curr_items.keys() {
        if !prev_items.contains_key(*id) {
            out.work_items_added.push((*id).to_string());
        }
    }
    for id in prev_items.keys() {
        if !curr_items.contains_key(*id) {
            out.work_items_removed.push((*id).to_string());
        }
    }
    for (id, curr_item) in &curr_items {
        if let Some(prev_item) = prev_items.get(*id) {
            if prev_item.status != curr_item.status || prev_item.title != curr_item.title {
                out.work_items_changed.push(WorkItemChange {
                    id: (*id).to_string(),
                    from_status: prev_item.status.clone(),
                    to_status: curr_item.status.clone(),
                });
            }
        }
    }

    let prev_artifacts = artifact_index(prev);
    let curr_artifacts = artifact_index(curr);
    for id in curr_artifacts.keys() {
        if !prev_artifacts.contains_key(*id) {
            out.artifacts_added.push((*id).to_string());
        }
    }
    for id in prev_artifacts.keys() {
        if !curr_artifacts.contains_key(*id) {
            out.artifacts_removed.push((*id).to_string());
        }
    }
    for (id, c) in &curr_artifacts {
        if let Some(p) = prev_artifacts.get(*id) {
            if p.bytes != c.bytes || p.modified != c.modified {
                out.artifacts_changed.push((*id).to_string());
            }
        }
    }

    let prev_anomalies: BTreeSet<String> = prev.summary.anomalies.iter().map(anomaly_key).collect();
    let curr_anomalies: BTreeSet<String> = curr.summary.anomalies.iter().map(anomaly_key).collect();
    out.anomalies_added = curr_anomalies
        .difference(&prev_anomalies)
        .cloned()
        .collect();
    out.anomalies_removed = prev_anomalies
        .difference(&curr_anomalies)
        .cloned()
        .collect();

    out
}

fn artifact_index(detail: &ProjectDetail) -> BTreeMap<&str, &MemoryArtifact> {
    let mut map = BTreeMap::new();
    for a in &detail.artifacts {
        map.insert(a.id.as_str(), a);
    }
    for item in &detail.work_items {
        for a in &item.artifacts {
            map.insert(a.id.as_str(), a);
        }
    }
    map
}

fn anomaly_key(a: &Anomaly) -> String {
    format!("{:?}:{}", a.kind, a.message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::{AnomalyKind, Counts, Ecosystem, Pointer, ProjectSummary};

    fn detail(status: &str) -> ProjectDetail {
        ProjectDetail {
            summary: ProjectSummary {
                id: "p".into(),
                name: "p".into(),
                path: "p".into(),
                ecosystem: Ecosystem::Trellis,
                confidence: 1.0,
                is_mirror: false,
                mirror_of: None,
                last_activity: None,
                counts: Counts::default(),
                anomalies: vec![],
            },
            work_items: vec![WorkItem {
                id: "t1".into(),
                title: "T1".into(),
                status: status.into(),
                assignee: None,
                created: None,
                updated: None,
                artifacts: vec![MemoryArtifact {
                    id: "t1:prd".into(),
                    kind: crate::contract::ArtifactKind::Prd,
                    pointer: Pointer::new("t1:prd", "prd.md"),
                    bytes: 10,
                    modified: None,
                }],
            }],
            artifacts: vec![],
        }
    }

    #[test]
    fn detects_status_change() {
        let prev = detail("planning");
        let curr = detail("in_progress");
        let d = diff_detail(&prev, &curr);
        assert_eq!(d.work_items_changed.len(), 1);
        assert_eq!(d.work_items_changed[0].from_status, "planning");
        assert!(!d.is_empty());
    }

    #[test]
    fn detects_artifact_change_by_size() {
        let prev = detail("planning");
        let mut curr = detail("planning");
        curr.work_items[0].artifacts[0].bytes = 99;
        let d = diff_detail(&prev, &curr);
        assert_eq!(d.artifacts_changed, vec!["t1:prd".to_string()]);
        let _ = AnomalyKind::EmptySpec;
    }
}
