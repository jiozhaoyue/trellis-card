use serde::{Deserialize, Serialize};

/// Which agent-memory ecosystem a project uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Ecosystem {
    Trellis,
    MiniTrellis,
    Both,
    Unknown,
}

impl Ecosystem {
    pub fn as_str(self) -> &'static str {
        match self {
            Ecosystem::Trellis => "trellis",
            Ecosystem::MiniTrellis => "mini-trellis",
            Ecosystem::Both => "both",
            Ecosystem::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ArtifactKind {
    Prd,
    Design,
    Implement,
    Check,
    Spec,
    Research,
    Journal,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AnomalyKind {
    PrdPlaceholder,
    UnarchivedCompleted,
    EmptySpec,
    MissingResearch,
    BrokenReference,
    MissingWorkflow,
    Stale,
}

/// A stable pointer to a file and an optional semantic anchor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pointer {
    pub stable_id: String,
    /// Path relative to the project root.
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<String>,
    pub valid: bool,
}

impl Pointer {
    pub fn new(stable_id: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            stable_id: stable_id.into(),
            path: path.into(),
            anchor: None,
            valid: true,
        }
    }

    pub fn with_anchor(mut self, anchor: impl Into<String>) -> Self {
        self.anchor = Some(anchor.into());
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryArtifact {
    pub id: String,
    pub kind: ArtifactKind,
    pub pointer: Pointer,
    pub bytes: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modified: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkItem {
    /// Stable id, unique within a project (e.g. the Trellis task slug).
    pub id: String,
    pub title: String,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assignee: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub artifacts: Vec<MemoryArtifact>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Anomaly {
    pub kind: AnomalyKind,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pointer: Option<Pointer>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Counts {
    pub tasks_active: u32,
    pub tasks_archived: u32,
    pub specs: u32,
    pub research: u32,
    pub journals: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSummary {
    /// Normalized absolute path (the identity of the project).
    pub id: String,
    pub name: String,
    /// Display path (absolute, original casing).
    pub path: String,
    pub ecosystem: Ecosystem,
    /// 1.0 when the ecosystem is unambiguous, lower when inferred only from a partial layout.
    pub confidence: f32,
    #[serde(default)]
    pub is_mirror: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mirror_of: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_activity: Option<String>,
    #[serde(default)]
    pub counts: Counts,
    #[serde(default)]
    pub anomalies: Vec<Anomaly>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectDetail {
    pub summary: ProjectSummary,
    #[serde(default)]
    pub work_items: Vec<WorkItem>,
    #[serde(default)]
    pub artifacts: Vec<MemoryArtifact>,
}

/// Compact project row for the machine layer: counts and anomaly kinds only.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectBrief {
    pub id: String,
    pub name: String,
    pub path: String,
    pub ecosystem: Ecosystem,
    pub confidence: f32,
    #[serde(default)]
    pub is_mirror: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_activity: Option<String>,
    pub tasks_active: u32,
    pub specs: u32,
    pub research: u32,
    pub anomalies: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub anomaly_kinds: Vec<String>,
}

impl ProjectBrief {
    pub fn from_summary(s: &ProjectSummary) -> Self {
        let mut kinds: Vec<String> = s
            .anomalies
            .iter()
            .map(|a| format!("{:?}", a.kind))
            .collect();
        kinds.sort();
        kinds.dedup();
        Self {
            id: s.id.clone(),
            name: s.name.clone(),
            path: s.path.clone(),
            ecosystem: s.ecosystem,
            confidence: s.confidence,
            is_mirror: s.is_mirror,
            last_activity: s.last_activity.clone(),
            tasks_active: s.counts.tasks_active,
            specs: s.counts.specs,
            research: s.counts.research,
            anomalies: s.anomalies.len() as u32,
            anomaly_kinds: kinds,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WorkspaceStats {
    pub projects: u32,
    pub mirrors: u32,
    pub active_tasks: u32,
    pub anomalies: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workspace {
    pub hostname: String,
    pub os: String,
    pub generated_at: String,
    pub projects: Vec<ProjectBrief>,
    pub stats: WorkspaceStats,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Layer {
    Machine,
    Project,
    Item,
}

/// A budgeted view of one layer. `truncated` means entries were dropped to fit the budget.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerView<T> {
    pub layer: Layer,
    pub token_estimate: u32,
    pub budget: u32,
    pub truncated: bool,
    pub omitted: u32,
    pub data: T,
}
