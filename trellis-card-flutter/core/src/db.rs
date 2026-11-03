use crate::contract::{Anomaly, Counts, Ecosystem, ProjectDetail, ProjectSummary};
use crate::util::{now_rfc3339, sha256_hex};
use anyhow::{Context, Result};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Snapshot {
    pub id: i64,
    pub created_at: String,
    pub content_hash: String,
    pub payload_json: String,
}

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        let conn = Connection::open(path)
            .with_context(|| format!("打开数据库失败：{}", path.display()))?;
        let store = Self { conn };
        store.init()?;
        Ok(store)
    }

    pub fn open_in_memory() -> Result<Self> {
        let store = Self {
            conn: Connection::open_in_memory()?,
        };
        store.init()?;
        Ok(store)
    }

    fn init(&self) -> Result<()> {
        self.conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA busy_timeout = 5000;
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS projects (
                id            TEXT PRIMARY KEY,
                name          TEXT NOT NULL,
                path          TEXT NOT NULL,
                ecosystem     TEXT NOT NULL,
                confidence    REAL NOT NULL,
                is_mirror     INTEGER NOT NULL DEFAULT 0,
                mirror_of     TEXT,
                last_activity TEXT,
                counts_json   TEXT NOT NULL,
                anomalies_json TEXT NOT NULL,
                updated_at    TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS snapshots (
                id           INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id   TEXT NOT NULL,
                created_at   TEXT NOT NULL,
                content_hash TEXT NOT NULL,
                payload_json TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_snapshots_project
                ON snapshots(project_id, id DESC);

            CREATE TABLE IF NOT EXISTS scan_cache (
                dir           TEXT PRIMARY KEY,
                mtime_us      INTEGER NOT NULL,
                subtree_empty INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS audit (
                id     INTEGER PRIMARY KEY AUTOINCREMENT,
                ts     TEXT NOT NULL,
                target TEXT NOT NULL,
                reason TEXT NOT NULL,
                result TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS migrations (
                project_id   TEXT PRIMARY KEY,
                migration_id TEXT NOT NULL,
                state        TEXT NOT NULL,
                created_at   TEXT NOT NULL,
                updated_at   TEXT NOT NULL,
                backup_path  TEXT,
                conflicts    INTEGER NOT NULL DEFAULT 0
            );
            "#,
        )?;
        Ok(())
    }

    pub fn upsert_project(&self, detail: &ProjectDetail) -> Result<()> {
        let s = &detail.summary;
        self.conn.execute(
            r#"
            INSERT INTO projects
                (id, name, path, ecosystem, confidence, is_mirror, mirror_of,
                 last_activity, counts_json, anomalies_json, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                path = excluded.path,
                ecosystem = excluded.ecosystem,
                confidence = excluded.confidence,
                is_mirror = excluded.is_mirror,
                mirror_of = excluded.mirror_of,
                last_activity = excluded.last_activity,
                counts_json = excluded.counts_json,
                anomalies_json = excluded.anomalies_json,
                updated_at = excluded.updated_at
            "#,
            params![
                s.id,
                s.name,
                s.path,
                s.ecosystem.as_str(),
                s.confidence as f64,
                if s.is_mirror { 1 } else { 0 },
                s.mirror_of,
                s.last_activity,
                serde_json::to_string(&s.counts)?,
                serde_json::to_string(&s.anomalies)?,
                now_rfc3339(),
            ],
        )?;
        Ok(())
    }

    pub fn save_snapshot(&self, detail: &ProjectDetail) -> Result<i64> {
        let payload = serde_json::to_string(detail)?;
        let hash = sha256_hex(payload.as_bytes());
        self.conn.execute(
            "INSERT INTO snapshots (project_id, created_at, content_hash, payload_json)
             VALUES (?1, ?2, ?3, ?4)",
            params![detail.summary.id, now_rfc3339(), hash, payload],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn latest_snapshot(&self, project_id: &str) -> Result<Option<Snapshot>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, created_at, content_hash, payload_json
             FROM snapshots WHERE project_id = ?1 ORDER BY id DESC LIMIT 1",
        )?;
        let row = stmt
            .query_row(params![project_id], |row| {
                Ok(Snapshot {
                    id: row.get(0)?,
                    created_at: row.get(1)?,
                    content_hash: row.get(2)?,
                    payload_json: row.get(3)?,
                })
            })
            .optional()?;
        Ok(row)
    }

    pub fn previous_snapshot(&self, project_id: &str, before_id: i64) -> Result<Option<Snapshot>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, created_at, content_hash, payload_json
             FROM snapshots WHERE project_id = ?1 AND id < ?2 ORDER BY id DESC LIMIT 1",
        )?;
        let row = stmt
            .query_row(params![project_id, before_id], |row| {
                Ok(Snapshot {
                    id: row.get(0)?,
                    created_at: row.get(1)?,
                    content_hash: row.get(2)?,
                    payload_json: row.get(3)?,
                })
            })
            .optional()?;
        Ok(row)
    }

    pub fn snapshot_by_id(&self, id: i64) -> Result<Option<Snapshot>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, created_at, content_hash, payload_json FROM snapshots WHERE id = ?1",
        )?;
        let row = stmt
            .query_row(params![id], |row| {
                Ok(Snapshot {
                    id: row.get(0)?,
                    created_at: row.get(1)?,
                    content_hash: row.get(2)?,
                    payload_json: row.get(3)?,
                })
            })
            .optional()?;
        Ok(row)
    }

    pub fn get_detail(&self, project_id: &str) -> Result<Option<ProjectDetail>> {
        let Some(snap) = self.latest_snapshot(project_id)? else {
            return Ok(None);
        };
        Ok(serde_json::from_str(&snap.payload_json).ok())
    }

    pub fn list_projects(&self) -> Result<Vec<ProjectSummary>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, path, ecosystem, confidence, is_mirror, mirror_of,
                    last_activity, counts_json, anomalies_json
             FROM projects ORDER BY path",
        )?;
        let rows = stmt.query_map([], |row| {
            let ecosystem: String = row.get(3)?;
            let counts_json: String = row.get(8)?;
            let anomalies_json: String = row.get(9)?;
            Ok(ProjectSummary {
                id: row.get(0)?,
                name: row.get(1)?,
                path: row.get(2)?,
                ecosystem: parse_ecosystem(&ecosystem),
                confidence: row.get::<_, f64>(4)? as f32,
                is_mirror: row.get::<_, i64>(5)? != 0,
                mirror_of: row.get(6)?,
                last_activity: row.get(7)?,
                counts: serde_json::from_str::<Counts>(&counts_json).unwrap_or_default(),
                anomalies: serde_json::from_str::<Vec<Anomaly>>(&anomalies_json)
                    .unwrap_or_default(),
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn load_scan_cache(&self) -> Result<crate::scan::ScanCache> {
        let mut stmt = self
            .conn
            .prepare("SELECT dir, mtime_us, subtree_empty FROM scan_cache")?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                (row.get::<_, i64>(1)?, row.get::<_, i64>(2)? != 0),
            ))
        })?;
        let mut map = crate::scan::ScanCache::new();
        for row in rows {
            let (key, value) = row?;
            map.insert(key, value);
        }
        Ok(map)
    }

    pub fn save_scan_cache(&self, entries: &[(String, i64, bool)]) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO scan_cache (dir, mtime_us, subtree_empty)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(dir) DO UPDATE SET
                     mtime_us = excluded.mtime_us,
                     subtree_empty = excluded.subtree_empty",
            )?;
            for (dir, mtime, empty) in entries {
                stmt.execute(params![dir, mtime, if *empty { 1 } else { 0 }])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn upsert_migration(&self, m: &crate::migrate::MigrationStatus) -> Result<()> {
        self.conn.execute(
            r#"
            INSERT INTO migrations
                (project_id, migration_id, state, created_at, updated_at, backup_path, conflicts)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ON CONFLICT(project_id) DO UPDATE SET
                migration_id = excluded.migration_id,
                state = excluded.state,
                created_at = excluded.created_at,
                updated_at = excluded.updated_at,
                backup_path = excluded.backup_path,
                conflicts = excluded.conflicts
            "#,
            params![
                &m.project_id,
                m.migration_id.clone().unwrap_or_default(),
                &m.state,
                m.created_at.clone().unwrap_or_default(),
                now_rfc3339(),
                &m.backup_path,
                m.conflicts as i64,
            ],
        )?;
        Ok(())
    }

    pub fn get_migration(
        &self,
        project_id: &str,
    ) -> Result<Option<crate::migrate::MigrationStatus>> {
        let mut stmt = self.conn.prepare(
            "SELECT project_id, migration_id, state, created_at, backup_path, conflicts
             FROM migrations WHERE project_id = ?1",
        )?;
        let row = stmt
            .query_row(params![project_id], |row| {
                Ok(crate::migrate::MigrationStatus {
                    project_id: row.get(0)?,
                    migration_id: Some(row.get::<_, String>(1)?).filter(|s| !s.is_empty()),
                    state: row.get(2)?,
                    created_at: Some(row.get::<_, String>(3)?).filter(|s| !s.is_empty()),
                    can_apply: false,
                    can_revert: false,
                    conflicts: row.get::<_, i64>(5)? as u32,
                    backup_path: row.get(4)?,
                })
            })
            .optional()?;
        Ok(row)
    }

    pub fn list_migrations(&self) -> Result<Vec<crate::migrate::MigrationStatus>> {
        let mut stmt = self.conn.prepare(
            "SELECT project_id, migration_id, state, created_at, backup_path, conflicts
             FROM migrations ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(crate::migrate::MigrationStatus {
                project_id: row.get(0)?,
                migration_id: Some(row.get::<_, String>(1)?).filter(|s| !s.is_empty()),
                state: row.get(2)?,
                created_at: Some(row.get::<_, String>(3)?).filter(|s| !s.is_empty()),
                can_apply: false,
                can_revert: false,
                conflicts: row.get::<_, i64>(5)? as u32,
                backup_path: row.get(4)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn audit(&self, target: &str, reason: &str, result: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO audit (ts, target, reason, result) VALUES (?1, ?2, ?3, ?4)",
            params![now_rfc3339(), target, reason, result],
        )?;
        Ok(())
    }

    pub fn audit_log(&self, limit: usize) -> Result<Vec<(String, String, String, String)>> {
        let mut stmt = self
            .conn
            .prepare("SELECT ts, target, reason, result FROM audit ORDER BY id DESC LIMIT ?1")?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }
}

fn parse_ecosystem(s: &str) -> Ecosystem {
    match s {
        "trellis" => Ecosystem::Trellis,
        "mini-trellis" => Ecosystem::MiniTrellis,
        "both" => Ecosystem::Both,
        _ => Ecosystem::Unknown,
    }
}

pub fn default_db_path() -> PathBuf {
    let base = std::env::var("TRELLIS_CARD_HOME")
        .map(PathBuf::from)
        .ok()
        .or_else(|| {
            std::env::var("APPDATA")
                .ok()
                .map(|p| PathBuf::from(p).join("trellis-card"))
        })
        .or_else(|| {
            std::env::var("XDG_DATA_HOME")
                .ok()
                .map(|p| PathBuf::from(p).join("trellis-card"))
        })
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .map(|p| PathBuf::from(p).join(".local/share/trellis-card"))
        })
        .unwrap_or_else(|| PathBuf::from(".trellis-card"));
    base.join("observatory.db")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::{AnomalyKind, ProjectDetail};

    fn detail(id: &str) -> ProjectDetail {
        ProjectDetail {
            summary: ProjectSummary {
                id: id.to_string(),
                name: "p".into(),
                path: id.into(),
                ecosystem: Ecosystem::Trellis,
                confidence: 1.0,
                is_mirror: false,
                mirror_of: None,
                last_activity: Some("2026-01-01T00:00:00Z".into()),
                counts: Counts::default(),
                anomalies: vec![Anomaly {
                    kind: AnomalyKind::EmptySpec,
                    message: "x".into(),
                    pointer: None,
                }],
            },
            work_items: vec![],
            artifacts: vec![],
        }
    }

    #[test]
    fn round_trips_project_and_snapshot() {
        let store = Store::open_in_memory().unwrap();
        let d = detail("d:/x");
        store.upsert_project(&d).unwrap();
        let id = store.save_snapshot(&d).unwrap();
        assert!(id > 0);
        let projects = store.list_projects().unwrap();
        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0].anomalies.len(), 1);
        assert!(store.get_detail("d:/x").unwrap().is_some());
    }

    #[test]
    fn writes_audit_log() {
        let store = Store::open_in_memory().unwrap();
        store.audit("d:/x/prd.md", "add pointer", "ok").unwrap();
        let log = store.audit_log(10).unwrap();
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].1, "d:/x/prd.md");
    }
}
