use crate::migrate::TaskSummary;
use crate::util::{now_rfc3339, sha256_hex};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileHashes {
    pub hash: String,
    pub size: u64,
    pub mode: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FileKind {
    File,
    Symlink,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestEntry {
    pub path: String,
    pub kind: FileKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pre: Option<FileHashes>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub post: Option<FileHashes>,
    pub action: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ToolInfo {
    pub mini_trellis: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trellis: Option<String>,
    pub tcard: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub schema_version: u32,
    pub migration_id: String,
    pub project_id: String,
    pub project_path: String,
    pub created_at: String,
    pub tool: ToolInfo,
    pub git: crate::migrate::command::GitInfo,
    pub state: String,
    pub dry_run_hash: String,
    #[serde(default)]
    pub entries: Vec<ManifestEntry>,
    #[serde(default)]
    pub tasks: TaskSummary,
    #[serde(default)]
    pub conflicts: Vec<String>,
    #[serde(default)]
    pub excluded_sensitive: u32,
    #[serde(default)]
    pub kept_after_revert: Vec<String>,
}

pub fn migrations_root() -> PathBuf {
    crate::db::default_db_path()
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("migrations")
}

pub fn project_dir(project_id: &str) -> PathBuf {
    let digest = sha256_hex(project_id.as_bytes());
    migrations_root().join(&digest[..16])
}

pub fn migration_dir(project_id: &str, migration_id: &str) -> PathBuf {
    project_dir(project_id).join(migration_id)
}

pub fn new_migration_id(project_id: &str) -> String {
    let stamp = now_rfc3339().trim_end_matches('Z').replace(['-', ':'], "");
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let salt = sha256_hex(format!("{project_id}:{stamp}:{nanos}").as_bytes());
    format!("{stamp}Z-{}", &salt[..6])
}

impl Manifest {
    pub fn dir(&self) -> PathBuf {
        migration_dir(&self.project_id, &self.migration_id)
    }

    pub fn save(&self) -> Result<()> {
        let dir = self.dir();
        std::fs::create_dir_all(&dir)
            .with_context(|| format!("创建迁移目录失败：{}", dir.display()))?;
        let target = dir.join("manifest.json");
        let tmp = dir.join("manifest.json.tmp");
        let text = serde_json::to_string_pretty(self)?;
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, &target)?;
        Ok(())
    }

    pub fn load(project_id: &str, migration_id: &str) -> Result<Self> {
        let path = migration_dir(project_id, migration_id).join("manifest.json");
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("读取迁移清单失败：{}", path.display()))?;
        Ok(serde_json::from_str(&text)?)
    }

    pub fn latest(project_id: &str) -> Result<Option<Self>> {
        let dir = project_dir(project_id);
        if !dir.is_dir() {
            return Ok(None);
        }
        let mut ids: Vec<String> = std::fs::read_dir(&dir)?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .filter_map(|e| e.file_name().to_str().map(str::to_string))
            .collect();
        ids.sort();
        for id in ids.iter().rev() {
            if let Ok(m) = Self::load(project_id, id) {
                return Ok(Some(m));
            }
        }
        Ok(None)
    }
}

/// A simple project lock file. Stale locks are refused, never stolen silently.
pub struct ProjectLock {
    path: PathBuf,
}

impl ProjectLock {
    pub fn acquire(project_id: &str, force: bool) -> Result<Self> {
        let dir = project_dir(project_id);
        std::fs::create_dir_all(&dir)?;
        let path = dir.join("lock");
        if path.exists() && !force {
            let holder = std::fs::read_to_string(&path).unwrap_or_default();
            anyhow::bail!("项目已有迁移锁，持有者：{}", holder.trim());
        }
        let body = format!("pid={} at={}\n", std::process::id(), now_rfc3339());
        std::fs::write(&path, body)?;
        Ok(Self { path })
    }
}

impl Drop for ProjectLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}
