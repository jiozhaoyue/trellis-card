//! Safe Trellis → mini-trellis migration orchestration.
//!
//! The conversion itself belongs to the upstream `mini-trellis migrate` command.
//! This module only adds what upstream does not provide: impact preview, mandatory
//! snapshots, three-way revert, verification and audit.

pub mod command;
pub mod manifest;
pub mod plan;
pub mod reconcile;
pub mod snapshot;

use serde::{Deserialize, Serialize};

pub const STATE_NONE: &str = "none";
pub const STATE_PREPARED: &str = "prepared";
pub const STATE_APPLYING: &str = "applying";
pub const STATE_APPLIED: &str = "applied";
pub const STATE_PARTIAL: &str = "partial";
pub const STATE_REVERTING: &str = "reverting";
pub const STATE_REVERTED: &str = "reverted";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TaskSummary {
    pub converged: u32,
    pub active: u32,
    pub archived: u32,
    pub root_files_left: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationPlan {
    pub project_id: String,
    pub project_path: String,
    pub ecosystem: String,
    pub migratable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocked_reason: Option<String>,
    pub tool_version: String,
    pub dry_run_text: String,
    pub dry_run_hash: String,
    #[serde(default)]
    pub deletes: Vec<String>,
    #[serde(default)]
    pub replaces: Vec<String>,
    #[serde(default)]
    pub host_updates: Vec<String>,
    #[serde(default)]
    pub tasks: TaskSummary,
    pub snapshot_files: u32,
    pub snapshot_bytes: u64,
    pub excluded_sensitive: u32,
    #[serde(default)]
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationStatus {
    pub project_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub migration_id: Option<String>,
    pub state: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    pub can_apply: bool,
    pub can_revert: bool,
    pub conflicts: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backup_path: Option<String>,
}

impl MigrationStatus {
    pub fn none(project_id: impl Into<String>) -> Self {
        Self {
            project_id: project_id.into(),
            migration_id: None,
            state: STATE_NONE.to_string(),
            created_at: None,
            can_apply: false,
            can_revert: false,
            conflicts: 0,
            backup_path: None,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VerifyReport {
    pub ok: bool,
    pub checked: u32,
    #[serde(default)]
    pub missing: Vec<String>,
    #[serde(default)]
    pub mismatched: Vec<String>,
    #[serde(default)]
    pub extra: Vec<String>,
    #[serde(default)]
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationResult {
    pub migration_id: String,
    pub state: String,
    pub exit_code: i32,
    pub stdout_tail: String,
    pub stderr_tail: String,
    pub verify: VerifyReport,
    #[serde(default)]
    pub conflicts: Vec<String>,
}
