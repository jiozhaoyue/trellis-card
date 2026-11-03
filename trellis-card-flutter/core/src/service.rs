use crate::contract::{LayerView, ProjectDetail, WorkItem, Workspace};
use crate::db::{default_db_path, Store};
use crate::diff::{diff_detail, ChangeSet};
use crate::extract::{ITEM_BUDGET, MACHINE_BUDGET, PROJECT_BUDGET};
use crate::migrate::manifest::{new_migration_id, Manifest, ManifestEntry, ProjectLock, ToolInfo};
use crate::migrate::plan::tail;
use crate::migrate::{
    command, plan, reconcile, snapshot, MigrationPlan, MigrationResult, MigrationStatus,
    VerifyReport, STATE_APPLIED, STATE_APPLYING, STATE_NONE, STATE_PARTIAL, STATE_PREPARED,
    STATE_REVERTED, STATE_REVERTING,
};
use crate::pointer::{excerpt, find_artifact};
use crate::scan::{ScanOptions, ScanResult};
use crate::util::{normalize_path, now_rfc3339};
use anyhow::{bail, Context, Result};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

pub struct Service {
    store: Store,
}

impl Service {
    pub fn open(path: &Path) -> Result<Self> {
        Ok(Self {
            store: Store::open(path)?,
        })
    }

    pub fn open_default() -> Result<Self> {
        Self::open(&default_db_path())
    }

    pub fn open_in_memory() -> Result<Self> {
        Ok(Self {
            store: Store::open_in_memory()?,
        })
    }

    pub fn store(&self) -> &Store {
        &self.store
    }

    /// Scan roots and persist every discovered project plus a snapshot.
    pub fn scan(&self, mut opts: ScanOptions) -> Result<ScanResult> {
        if opts.roots.is_empty() {
            opts.roots = crate::scan::default_roots();
        }
        let cache = self.store.load_scan_cache()?;
        let (result, entries) = crate::scan::scan_with_cache(&opts, &cache);
        for detail in &result.projects {
            self.store.upsert_project(detail)?;
            self.store.save_snapshot(detail)?;
        }
        self.store.save_scan_cache(&entries)?;
        Ok(result)
    }
    pub fn list_machine(&self, budget: u32) -> Result<LayerView<Workspace>> {
        let projects = self.store.list_projects()?;
        Ok(crate::extract::machine_view(projects, budget))
    }

    pub fn list_machine_default(&self) -> Result<LayerView<Workspace>> {
        self.list_machine(MACHINE_BUDGET)
    }

    pub fn resolve_project(&self, selector: &str) -> Result<Option<ProjectDetail>> {
        let projects = self.store.list_projects()?;
        let normalized = normalize_path(Path::new(selector));
        if let Some(p) = projects.iter().find(|p| p.id == normalized) {
            return self.store.get_detail(&p.id);
        }
        if let Some(p) = projects
            .iter()
            .find(|p| p.path == selector || p.name == selector || p.id.ends_with(&normalized))
        {
            return self.store.get_detail(&p.id);
        }
        Ok(None)
    }

    pub fn project_view(&self, selector: &str) -> Result<Option<LayerView<ProjectDetail>>> {
        Ok(self
            .resolve_project(selector)?
            .map(|d| crate::extract::project_view(d, PROJECT_BUDGET)))
    }

    pub fn fact(&self, project: &str, item_id: &str) -> Result<Option<LayerView<WorkItem>>> {
        let Some(detail) = self.resolve_project(project)? else {
            return Ok(None);
        };
        let item = detail
            .work_items
            .into_iter()
            .find(|w| w.id == item_id || w.id.starts_with(item_id));
        Ok(item.map(|i| crate::extract::item_view(i, ITEM_BUDGET)))
    }

    /// Look a work item up across every known project.
    pub fn find_item(&self, item_id: &str) -> Result<Option<(String, LayerView<WorkItem>)>> {
        for summary in self.store.list_projects()? {
            let Some(detail) = self.store.get_detail(&summary.id)? else {
                continue;
            };
            if let Some(item) = detail
                .work_items
                .into_iter()
                .find(|w| w.id == item_id || w.id.starts_with(item_id))
            {
                return Ok(Some((
                    summary.path.clone(),
                    crate::extract::item_view(item, ITEM_BUDGET),
                )));
            }
        }
        Ok(None)
    }

    pub fn pointer_text(&self, stable_id: &str, context_lines: usize) -> Result<Option<String>> {
        let projects = self.store.list_projects()?;
        for summary in projects {
            let Some(detail) = self.store.get_detail(&summary.id)? else {
                continue;
            };
            if let Some(artifact) = find_artifact(&detail, stable_id) {
                let root = PathBuf::from(&summary.path);
                let text = excerpt(&root, &artifact.pointer, context_lines)?;
                return Ok(Some(text));
            }
        }
        Ok(None)
    }

    /// Diff the latest snapshot against the previous one, or against `since`.
    pub fn diff(&self, project: &str, since: Option<i64>) -> Result<Option<ChangeSet>> {
        let Some(detail) = self.resolve_project(project)? else {
            return Ok(None);
        };
        let Some(latest) = self.store.latest_snapshot(&detail.summary.id)? else {
            return Ok(None);
        };
        let baseline = match since {
            Some(id) => self.store.snapshot_by_id(id)?,
            None => self
                .store
                .previous_snapshot(&detail.summary.id, latest.id)?,
        };
        let Some(base) = baseline else {
            return Ok(Some(ChangeSet {
                project_id: detail.summary.id.clone(),
                ..Default::default()
            }));
        };
        let prev: ProjectDetail =
            serde_json::from_str(&base.payload_json).context("历史快照无法解析")?;
        let curr: ProjectDetail =
            serde_json::from_str(&latest.payload_json).context("最新快照无法解析")?;
        Ok(Some(diff_detail(&prev, &curr)))
    }

    fn project_root(&self, selector: &str) -> Result<(String, String, PathBuf)> {
        let Some(detail) = self.resolve_project(selector)? else {
            bail!("project not found: {selector}");
        };
        let root = PathBuf::from(&detail.summary.path);
        Ok((
            detail.summary.id.clone(),
            detail.summary.ecosystem.as_str().to_string(),
            root,
        ))
    }

    /// Preview what the upstream migrate command would do. Read-only.
    pub fn migrate_plan(&self, selector: &str) -> Result<MigrationPlan> {
        let (project_id, ecosystem, root) = self.project_root(selector)?;
        let version = command::mini_trellis_version(&root)?;
        let dry = command::mini_trellis_dry_run(&root)?;
        let scope = snapshot::collect_scope(&root)?;
        Ok(plan::build_plan(
            &project_id,
            &root.to_string_lossy(),
            &ecosystem,
            &dry,
            &version,
            &scope,
        ))
    }

    /// Snapshot first, then run the official migrate command.
    pub fn migrate_apply(
        &self,
        selector: &str,
        expected_plan_hash: Option<&str>,
        allow_dirty: bool,
        force_unlock: bool,
    ) -> Result<MigrationResult> {
        let (project_id, _, root) = self.project_root(selector)?;
        let plan = self.migrate_plan(selector)?;
        if !plan.migratable {
            bail!(
                "项目不可迁移：{}",
                plan.blocked_reason.unwrap_or_else(|| "未知原因".into())
            );
        }
        if let Some(expected) = expected_plan_hash {
            if expected != plan.dry_run_hash {
                bail!("迁移计划已漂移：请重新预览后再执行");
            }
        }
        let git = command::git_info(&root);
        if git.dirty && !allow_dirty {
            bail!("项目有未提交改动；确认后使用 --allow-dirty 重新执行");
        }

        let _lock = ProjectLock::acquire(&project_id, force_unlock)?;
        let migration_id = new_migration_id(&project_id);
        let mdir = crate::migrate::manifest::migration_dir(&project_id, &migration_id);
        std::fs::create_dir_all(&mdir)?;
        std::fs::write(mdir.join("dry-run.txt"), &plan.dry_run_text)?;

        let scope = snapshot::collect_scope(&root)?;
        let entries = snapshot::write_snapshot(&root, &mdir, &scope)?;
        let mut manifest = Manifest {
            schema_version: 1,
            migration_id: migration_id.clone(),
            project_id: project_id.clone(),
            project_path: root.to_string_lossy().to_string(),
            created_at: now_rfc3339(),
            tool: ToolInfo {
                mini_trellis: plan.tool_version.clone(),
                trellis: None,
                tcard: env!("CARGO_PKG_VERSION").to_string(),
            },
            git,
            state: STATE_PREPARED.to_string(),
            dry_run_hash: plan.dry_run_hash.clone(),
            entries,
            tasks: plan.tasks.clone(),
            conflicts: vec![],
            excluded_sensitive: plan.excluded_sensitive,
            kept_after_revert: vec![],
        };
        manifest.save()?;
        self.record_status(&manifest);

        manifest.state = STATE_APPLYING.to_string();
        manifest.save()?;
        self.record_status(&manifest);

        let run = command::mini_trellis_migrate(&root);
        let (code, stdout, stderr) = match run {
            Ok(o) => (o.code, o.stdout, o.stderr),
            Err(err) => (-1, String::new(), err.to_string()),
        };

        let current = snapshot::scan_current(&root)?;
        merge_post_entries(&mut manifest.entries, &current);
        manifest.state = if code == 0 {
            STATE_APPLIED.to_string()
        } else {
            STATE_PARTIAL.to_string()
        };
        manifest.save()?;
        self.record_status(&manifest);

        let doctor = command::mini_trellis_doctor(&root);
        let mut verify = verify_manifest(&manifest, &root, false)?;
        if let Ok(o) = &doctor {
            if !o.ok() {
                verify.notes.push(format!(
                    "doctor 退出码 {}：{}",
                    o.code,
                    tail(&o.stderr, 300)
                ));
            } else {
                verify.notes.push("doctor 通过".to_string());
            }
        } else if let Err(e) = doctor {
            verify.notes.push(format!("doctor 执行失败：{e}"));
        }

        let _ = self.scan(ScanOptions {
            roots: vec![root.clone()],
            max_depth: 6,
            follow_links: false,
        });
        reconcile::write_report(&mdir, "apply", &verify)?;
        self.store.audit(
            &format!("migrate:{}", root.display()),
            "apply",
            &format!("{migration_id} -> {} (exit {code})", manifest.state),
        )?;

        Ok(MigrationResult {
            migration_id,
            state: manifest.state.clone(),
            exit_code: code,
            stdout_tail: tail(&stdout, 2000),
            stderr_tail: tail(&stderr, 2000),
            verify,
            conflicts: vec![],
        })
    }

    /// Restore the pre-migration snapshot with three-way conflict preservation.
    pub fn migrate_revert(
        &self,
        selector: &str,
        migration: Option<&str>,
        force_unlock: bool,
    ) -> Result<MigrationResult> {
        let (project_id, _, root) = self.project_root(selector)?;
        let manifest = match migration {
            Some(id) => Manifest::load(&project_id, id)?,
            None => Manifest::latest(&project_id)?
                .ok_or_else(|| anyhow::anyhow!("没有可回滚的迁移快照"))?,
        };
        if manifest.state == STATE_REVERTED {
            bail!("该迁移已经回滚过，拒绝重复执行");
        }
        if matches!(manifest.state.as_str(), STATE_APPLYING | STATE_REVERTING) {
            bail!("迁移仍在进行中，不能回滚");
        }

        let _lock = ProjectLock::acquire(&project_id, force_unlock)?;
        let mdir = manifest.dir();
        let current = snapshot::scan_current(&root)?;
        let revert_plan = reconcile::compute(&manifest, &current);
        reconcile::write_report(&mdir, "revert-plan", &revert_plan)?;

        let conflicts = reconcile::apply(&mdir, &root, &manifest, &revert_plan)?;

        let mut manifest = manifest;
        manifest.state = STATE_REVERTING.to_string();
        manifest.save()?;
        self.record_status(&manifest);

        let mut verify = verify_manifest(&manifest, &root, true)?;
        match command::trellis_task_count(&root)? {
            Some(n) => verify
                .notes
                .push(format!("Trellis task.py list 识别到 {n} 个任务")),
            None => verify
                .notes
                .push("未能执行 task.py list；请手动确认 Trellis 结构".to_string()),
        }
        for path in &revert_plan.new_knowledge {
            verify.notes.push(format!("保留迁移后知识：{path}"));
        }

        let _ = self.scan(ScanOptions {
            roots: vec![root.clone()],
            max_depth: 6,
            follow_links: false,
        });

        manifest.state = STATE_REVERTED.to_string();
        manifest.conflicts = conflicts.clone();
        manifest.kept_after_revert = revert_plan.new_knowledge.clone();
        manifest.save()?;
        self.record_status(&manifest);
        reconcile::write_report(&mdir, "revert", &verify)?;
        self.store.audit(
            &format!("migrate:{}", root.display()),
            "revert",
            &format!(
                "{} -> {} conflicts={}",
                manifest.migration_id,
                manifest.state,
                conflicts.len()
            ),
        )?;

        Ok(MigrationResult {
            migration_id: manifest.migration_id.clone(),
            state: manifest.state.clone(),
            exit_code: 0,
            stdout_tail: String::new(),
            stderr_tail: String::new(),
            verify,
            conflicts,
        })
    }

    pub fn migrate_verify(&self, selector: &str, migration: Option<&str>) -> Result<VerifyReport> {
        let (project_id, _, root) = self.project_root(selector)?;
        let manifest = match migration {
            Some(id) => Manifest::load(&project_id, id)?,
            None => {
                Manifest::latest(&project_id)?.ok_or_else(|| anyhow::anyhow!("没有迁移记录"))?
            }
        };
        let after_revert = manifest.state == STATE_REVERTED;
        verify_manifest(&manifest, &root, after_revert)
    }

    pub fn migrate_status(&self, selector: &str) -> Result<MigrationStatus> {
        let (project_id, ecosystem, _) = self.project_root(selector)?;
        let mut status = self
            .store
            .get_migration(&project_id)?
            .unwrap_or_else(|| MigrationStatus::none(&project_id));
        let ecosystem_ok = matches!(ecosystem.as_str(), "trellis" | "both");
        let manifest_ok = status
            .migration_id
            .as_deref()
            .map(|mid| {
                crate::migrate::manifest::migration_dir(&project_id, mid)
                    .join("manifest.json")
                    .is_file()
            })
            .unwrap_or(false);
        status.can_apply =
            ecosystem_ok && matches!(status.state.as_str(), STATE_NONE | STATE_REVERTED);
        status.can_revert = manifest_ok
            && matches!(
                status.state.as_str(),
                STATE_PREPARED | STATE_APPLIED | STATE_PARTIAL
            );
        if status.backup_path.is_none() {
            if let Some(mid) = &status.migration_id {
                let dir = crate::migrate::manifest::migration_dir(&project_id, mid);
                if dir.is_dir() {
                    status.backup_path = Some(dir.join("pre").to_string_lossy().to_string());
                }
            }
        }
        Ok(status)
    }

    pub fn migrate_list(&self) -> Result<Vec<MigrationStatus>> {
        let mut list = self.store.list_migrations()?;
        for status in &mut list {
            let manifest_exists = status
                .migration_id
                .as_deref()
                .map(|mid| {
                    crate::migrate::manifest::migration_dir(&status.project_id, mid)
                        .join("manifest.json")
                        .is_file()
                })
                .unwrap_or(false);
            status.can_revert = manifest_exists
                && matches!(
                    status.state.as_str(),
                    STATE_PREPARED | STATE_APPLIED | STATE_PARTIAL
                );
            status.can_apply = matches!(status.state.as_str(), STATE_NONE | STATE_REVERTED);
        }
        Ok(list)
    }

    fn record_status(&self, manifest: &Manifest) {
        let status = MigrationStatus {
            project_id: manifest.project_id.clone(),
            migration_id: Some(manifest.migration_id.clone()),
            state: manifest.state.clone(),
            created_at: Some(manifest.created_at.clone()),
            can_apply: false,
            can_revert: matches!(
                manifest.state.as_str(),
                STATE_PREPARED | STATE_APPLIED | STATE_PARTIAL
            ),
            conflicts: manifest.conflicts.len() as u32,
            backup_path: Some(manifest.dir().join("pre").to_string_lossy().to_string()),
        };
        let _ = self.store.upsert_migration(&status);
    }
}

fn merge_post_entries(
    entries: &mut Vec<ManifestEntry>,
    current: &HashMap<String, crate::migrate::manifest::FileHashes>,
) {
    let mut known: HashSet<String> = entries.iter().map(|e| e.path.clone()).collect();
    for entry in entries.iter_mut() {
        let post = current.get(&entry.path).cloned();
        entry.action = match (&entry.pre, &post) {
            (Some(pre), Some(p)) if pre.hash == p.hash => "unchanged",
            (Some(_), Some(_)) => "replaced",
            (Some(_), None) => "deleted",
            (None, Some(_)) => "created",
            (None, None) => "pending",
        }
        .to_string();
        entry.post = post;
    }
    for (path, hashes) in current {
        if known.remove(path) {
            continue;
        }
        entries.push(ManifestEntry {
            path: path.clone(),
            kind: crate::migrate::manifest::FileKind::File,
            pre: None,
            post: Some(hashes.clone()),
            action: "created".to_string(),
        });
    }
    entries.sort_by(|a, b| a.path.cmp(&b.path));
}

fn verify_manifest(manifest: &Manifest, root: &Path, after_revert: bool) -> Result<VerifyReport> {
    let mut report = VerifyReport::default();
    let current = snapshot::scan_current(root)?;

    for entry in &manifest.entries {
        if entry.pre.is_some() {
            report.checked += 1;
            let pre_path = manifest.dir().join("pre").join(&entry.path);
            match snapshot::file_hashes(&pre_path) {
                Ok(h) if Some(&h.hash) == entry.pre.as_ref().map(|p| &p.hash) => {}
                _ => report.mismatched.push(format!("snapshot:{}", entry.path)),
            }
        }
        if after_revert {
            if let Some(pre) = &entry.pre {
                match current.get(&entry.path) {
                    Some(cur) if cur.hash == pre.hash => {}
                    Some(_) => report.mismatched.push(entry.path.clone()),
                    None => report.missing.push(entry.path.clone()),
                }
            }
        } else if let Some(post) = &entry.post {
            report.checked += 1;
            match current.get(&entry.path) {
                Some(cur) if cur.hash == post.hash => {}
                Some(_) => report.mismatched.push(entry.path.clone()),
                None => report.missing.push(entry.path.clone()),
            }
        } else if current.contains_key(&entry.path) {
            report.extra.push(entry.path.clone());
        }
    }

    let known: HashSet<&str> = manifest.entries.iter().map(|e| e.path.as_str()).collect();
    for path in current.keys() {
        if !known.contains(path.as_str()) {
            report.extra.push(path.clone());
        }
    }

    report.ok = report.missing.is_empty() && report.mismatched.is_empty();
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    fn fixture() -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        let proj = tmp.path().join("proj");
        fs::create_dir_all(proj.join(".trellis/tasks/t1/research")).unwrap();
        fs::write(
            proj.join(".trellis/tasks/t1/task.json"),
            r#"{"id":"t1","title":"Task One","status":"in_progress","assignee":"me"}"#,
        )
        .unwrap();
        fs::write(
            proj.join(".trellis/tasks/t1/prd.md"),
            "# PRD\n\n## Requirements\n\n- real requirement\n",
        )
        .unwrap();
        fs::write(proj.join(".trellis/tasks/t1/research/note.md"), "note").unwrap();
        tmp
    }

    #[test]
    fn scan_list_fact_pointer_round_trip() {
        let tmp = fixture();
        let service = Service::open_in_memory().unwrap();
        let result = service
            .scan(ScanOptions {
                roots: vec![tmp.path().to_path_buf()],
                max_depth: 6,
                follow_links: false,
            })
            .unwrap();
        assert_eq!(result.projects.len(), 1);

        let machine = service.list_machine_default().unwrap();
        assert_eq!(machine.data.projects.len(), 1);
        assert_eq!(machine.data.stats.active_tasks, 1);

        let project_path = tmp.path().join("proj");
        let fact = service
            .fact(project_path.to_str().unwrap(), "t1")
            .unwrap()
            .unwrap();
        assert_eq!(fact.data.title, "Task One");
        assert!(!fact.data.artifacts.is_empty());

        let prd = "trellis:t1:prd";
        let text = service.pointer_text(prd, 5).unwrap().unwrap();
        assert!(text.contains("Requirements"));
    }

    #[test]
    fn diff_reports_change_between_snapshots() {
        let tmp = fixture();
        let service = Service::open_in_memory().unwrap();
        let project_path = tmp.path().join("proj");
        service
            .scan(ScanOptions {
                roots: vec![tmp.path().to_path_buf()],
                max_depth: 6,
                follow_links: false,
            })
            .unwrap();

        std::fs::write(
            project_path.join(".trellis/tasks/t1/task.json"),
            r#"{"id":"t1","title":"Task One","status":"completed","assignee":"me"}"#,
        )
        .unwrap();
        service
            .scan(ScanOptions {
                roots: vec![tmp.path().to_path_buf()],
                max_depth: 6,
                follow_links: false,
            })
            .unwrap();

        let change = service
            .diff(project_path.to_str().unwrap(), None)
            .unwrap()
            .unwrap();
        assert_eq!(change.work_items_changed.len(), 1);
    }

    #[cfg(windows)]
    fn fake_mini_trellis(dir: &Path) -> PathBuf {
        let path = dir.join("fake-mini-trellis.cmd");
        let script = r#"@echo off
if "%~1"=="--version" goto :version
if "%~1"=="doctor" goto :doctor
if "%~1"=="migrate" goto :migrate
exit /b 1

:version
echo 0.3.2
exit /b 0

:doctor
echo {"ok":true}
exit /b 0

:dry
echo Will be deleted ^(1^):
echo   - .trellis/workflow.md
echo Framework files to replace:
echo   ~ .trellis/config.yaml
echo Will be converged into .trellis/research/ ^(1 task^(s^): 1 active, 0 archived^):
echo   - 2 item^(s^), 3 KB leave the topics:
echo Dry run - no files were modified.
exit /b 0

:migrate
if "%~2"=="--dry-run" goto :dry
if exist ".fail-migrate" goto :fail
del /q ".trellis\workflow.md" 2>nul
if not exist ".trellis\research" mkdir ".trellis\research"
if exist ".trellis\tasks\t1" move ".trellis\tasks\t1" ".trellis\research\t1" >nul
exit /b 0

:fail
del /q ".trellis\workflow.md" 2>nul
exit /b 1
"#;
        std::fs::write(&path, script.replace('\n', "\r\n")).unwrap();
        path
    }

    #[cfg(windows)]
    #[test]
    fn migrate_apply_then_revert_round_trips() {
        let _guard = ENV_LOCK.lock().unwrap();
        let tmp = fixture();
        let project_path = tmp.path().join("proj");
        std::fs::create_dir_all(project_path.join(".trellis/scripts")).unwrap();
        std::fs::write(
            project_path.join(".trellis/scripts/task.py"),
            "print('list')",
        )
        .unwrap();
        std::fs::write(project_path.join(".trellis/workflow.md"), "# workflow").unwrap();
        std::fs::create_dir_all(project_path.join(".claude")).unwrap();
        std::fs::write(project_path.join(".claude/settings.json"), "{}").unwrap();

        let fake = fake_mini_trellis(tmp.path());
        std::env::set_var("TCARD_MINI_TRELLIS", &fake);

        let service = Service::open_in_memory().unwrap();
        service
            .scan(ScanOptions {
                roots: vec![project_path.clone()],
                max_depth: 6,
                follow_links: false,
            })
            .unwrap();

        let plan = service
            .migrate_plan(project_path.to_str().unwrap())
            .unwrap();
        assert!(plan.migratable);
        assert_eq!(plan.tool_version, "0.3.2");
        assert!(plan.deletes.contains(&".trellis/workflow.md".to_string()));
        assert!(plan.snapshot_files >= 4);

        let result = service
            .migrate_apply(
                project_path.to_str().unwrap(),
                Some(&plan.dry_run_hash),
                true,
                false,
            )
            .unwrap();
        assert_eq!(result.state, "applied");
        assert_eq!(result.exit_code, 0);
        assert!(!project_path.join(".trellis/workflow.md").exists());
        assert!(project_path.join(".trellis/research/t1/prd.md").exists());

        let status = service
            .migrate_status(project_path.to_str().unwrap())
            .unwrap();
        assert!(status.can_revert);
        assert_eq!(status.state, "applied");

        let revert = service
            .migrate_revert(project_path.to_str().unwrap(), None, false)
            .unwrap();
        assert_eq!(revert.state, "reverted");
        assert!(project_path.join(".trellis/workflow.md").exists());
        assert!(project_path.join(".trellis/tasks/t1/prd.md").exists());
        assert!(!project_path.join(".trellis/research/t1/prd.md").exists());
        assert!(revert.verify.ok, "{:?}", revert.verify);

        std::env::remove_var("TCARD_MINI_TRELLIS");
    }

    #[cfg(windows)]
    #[test]
    fn partial_migration_can_be_reverted() {
        let _guard = ENV_LOCK.lock().unwrap();
        let tmp = fixture();
        let project_path = tmp.path().join("proj");
        std::fs::create_dir_all(project_path.join(".trellis/scripts")).unwrap();
        std::fs::write(
            project_path.join(".trellis/scripts/task.py"),
            "print('list')",
        )
        .unwrap();
        std::fs::write(project_path.join(".trellis/workflow.md"), "# workflow").unwrap();
        std::fs::write(project_path.join(".fail-migrate"), "1").unwrap();

        let fake = fake_mini_trellis(tmp.path());
        std::env::set_var("TCARD_MINI_TRELLIS", &fake);
        let service = Service::open_in_memory().unwrap();
        service
            .scan(ScanOptions {
                roots: vec![project_path.clone()],
                max_depth: 6,
                follow_links: false,
            })
            .unwrap();

        let result = service
            .migrate_apply(project_path.to_str().unwrap(), None, true, false)
            .unwrap();
        assert_eq!(result.state, "partial");
        assert_ne!(result.exit_code, 0);
        assert!(!project_path.join(".trellis/workflow.md").exists());

        let revert = service
            .migrate_revert(project_path.to_str().unwrap(), None, false)
            .unwrap();
        assert_eq!(revert.state, "reverted");
        assert!(project_path.join(".trellis/workflow.md").exists());
        assert!(revert.verify.ok, "{:?}", revert.verify);

        std::fs::remove_file(project_path.join(".fail-migrate")).unwrap();
        std::env::remove_var("TCARD_MINI_TRELLIS");
    }

    #[cfg(windows)]
    #[test]
    fn apply_refuses_drifted_plan_hash() {
        let _guard = ENV_LOCK.lock().unwrap();
        let tmp = fixture();
        let project_path = tmp.path().join("proj");
        let fake = fake_mini_trellis(tmp.path());
        std::env::set_var("TCARD_MINI_TRELLIS", &fake);
        let service = Service::open_in_memory().unwrap();
        service
            .scan(ScanOptions {
                roots: vec![project_path.clone()],
                max_depth: 6,
                follow_links: false,
            })
            .unwrap();
        let err = service
            .migrate_apply(project_path.to_str().unwrap(), Some("wrong"), true, false)
            .unwrap_err();
        assert!(err.to_string().contains("漂移"));
        std::env::remove_var("TCARD_MINI_TRELLIS");
    }
}
