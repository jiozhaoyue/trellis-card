use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use trellis_card_core::scan::ScanOptions;
use trellis_card_core::service::Service;

#[derive(Parser)]
#[command(
    name = "tcard",
    version,
    about = "Machine-wide observer for Trellis and mini-trellis projects"
)]
struct Cli {
    /// Database path. Defaults to the per-user data directory.
    #[arg(long)]
    db: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Scan roots and persist discovered projects.
    Scan {
        /// Root to scan. Repeatable. Defaults to the current directory.
        #[arg(long = "root", short = 'r')]
        roots: Vec<PathBuf>,
        /// Scan every fixed drive and WSL distribution on this machine.
        #[arg(long)]
        all: bool,
        /// Maximum directory depth.
        #[arg(long, default_value_t = 6)]
        depth: usize,
        #[arg(long)]
        json: bool,
    },
    /// Show the machine, project, or item layer.
    List {
        #[arg(long, default_value = "machine")]
        layer: String,
        #[arg(long)]
        project: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Show one work item's structured facts.
    Fact {
        task: String,
        #[arg(long)]
        project: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Read a bounded excerpt for an artifact pointer.
    Pointer {
        stable_id: String,
        #[arg(long, default_value_t = 40)]
        context: usize,
        #[arg(long)]
        json: bool,
    },
    /// Compare the latest snapshot with the previous one (or a given snapshot id).
    Diff {
        #[arg(long)]
        project: String,
        #[arg(long)]
        since: Option<i64>,
        #[arg(long)]
        json: bool,
    },
    /// Show the write-authorization audit log.
    Audit {
        #[arg(long, default_value_t = 50)]
        limit: usize,
    },
    /// Print an MCP client configuration snippet.
    McpConfig {
        /// claude | codex | generic
        #[arg(long, default_value = "generic")]
        host: String,
        /// Database path to embed. Defaults to the service database.
        #[arg(long)]
        db: Option<PathBuf>,
    },
    /// Safe Trellis → mini-trellis migration with snapshot and revert.
    Migrate {
        #[command(subcommand)]
        action: MigrateAction,
    },
}

#[derive(Subcommand)]
enum MigrateAction {
    /// Preview the upstream migrate plan. Read-only.
    Plan {
        #[arg(long)]
        project: String,
        #[arg(long)]
        json: bool,
    },
    /// Snapshot, then run the official migrate command.
    Apply {
        #[arg(long)]
        project: String,
        #[arg(long)]
        plan_hash: Option<String>,
        /// Required for non-interactive execution.
        #[arg(long)]
        yes: bool,
        #[arg(long)]
        allow_dirty: bool,
        #[arg(long)]
        force_unlock: bool,
        #[arg(long)]
        json: bool,
    },
    /// Verify a migration snapshot and the current tree.
    Verify {
        #[arg(long)]
        project: String,
        #[arg(long)]
        migration: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Restore the pre-migration snapshot with conflict preservation.
    Revert {
        #[arg(long)]
        project: String,
        #[arg(long)]
        migration: Option<String>,
        #[arg(long)]
        yes: bool,
        #[arg(long)]
        force_unlock: bool,
        #[arg(long)]
        json: bool,
    },
    /// Show migration state for one project.
    Status {
        #[arg(long)]
        project: String,
        #[arg(long)]
        json: bool,
    },
    /// List every recorded migration.
    List {
        #[arg(long)]
        json: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let service = match cli.db {
        Some(path) => Service::open(&path)?,
        None => Service::open_default()?,
    };

    match cli.command {
        Command::Scan {
            mut roots,
            all,
            depth,
            json,
        } => {
            if all {
                roots = trellis_card_core::scan::default_roots();
            }
            if roots.is_empty() {
                roots = vec![std::env::current_dir()?];
            }
            let result = service.scan(ScanOptions {
                roots,
                max_depth: depth,
                follow_links: false,
            })?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "scanned_dirs": result.scanned_dirs,
                        "errors": result.errors,
                        "projects": result.projects.len(),
                    }))?
                );
            } else {
                println!(
                    "scanned dirs: {}  errors: {}  projects: {}",
                    result.scanned_dirs,
                    result.errors,
                    result.projects.len()
                );
                for p in &result.projects {
                    println!(
                        "  {:<10} {:>2} tasks  {} anomalies  {}",
                        p.summary.ecosystem.as_str(),
                        p.summary.counts.tasks_active,
                        p.summary.anomalies.len(),
                        p.summary.path
                    );
                }
            }
        }
        Command::List {
            layer,
            project,
            json,
        } => match layer.as_str() {
            "machine" => {
                let view = service.list_machine_default()?;
                if json {
                    println!("{}", serde_json::to_string_pretty(&view)?);
                } else {
                    println!(
                        "host {}  projects {}  mirrors {}  active tasks {}  anomalies {}",
                        view.data.hostname,
                        view.data.stats.projects,
                        view.data.stats.mirrors,
                        view.data.stats.active_tasks,
                        view.data.stats.anomalies
                    );
                    println!(
                        "token estimate {}/{}  truncated {}  omitted {}",
                        view.token_estimate, view.budget, view.truncated, view.omitted
                    );
                    for p in &view.data.projects {
                        println!(
                            "  {:<12} {:>2} tasks  {:>2} anomalies  {}",
                            p.ecosystem.as_str(),
                            p.tasks_active,
                            p.anomalies,
                            p.path
                        );
                    }
                }
            }
            "project" => {
                let Some(selector) = project else {
                    anyhow::bail!("--project is required for layer=project");
                };
                let Some(view) = service.project_view(&selector)? else {
                    anyhow::bail!("project not found: {selector}");
                };
                if json {
                    println!("{}", serde_json::to_string_pretty(&view)?);
                } else {
                    println!(
                        "{} [{}] token {}/{}",
                        view.data.summary.path,
                        view.data.summary.ecosystem.as_str(),
                        view.token_estimate,
                        view.budget
                    );
                    for w in &view.data.work_items {
                        println!("  {:<12} {:<4} {}", w.status, w.artifacts.len(), w.id);
                    }
                    for a in &view.data.artifacts {
                        println!(
                            "  artifact {:<10} {}",
                            format!("{:?}", a.kind),
                            a.pointer.path
                        );
                    }
                }
            }
            other => anyhow::bail!("unknown layer: {other}"),
        },
        Command::Fact {
            task,
            project,
            json,
        } => {
            let found = match project {
                Some(p) => service.fact(&p, &task)?.map(|v| (p, v)),
                None => service.find_item(&task)?,
            };
            let Some((where_, view)) = found else {
                anyhow::bail!("task not found: {task}");
            };
            if json {
                println!("{}", serde_json::to_string_pretty(&view)?);
            } else {
                println!(
                    "{}  [{}]  {}  token {}/{}",
                    view.data.id, view.data.status, where_, view.token_estimate, view.budget
                );
                for a in &view.data.artifacts {
                    println!("  {:<10} {}", format!("{:?}", a.kind), a.id);
                }
            }
        }
        Command::Pointer {
            stable_id,
            context,
            json,
        } => {
            let Some(text) = service.pointer_text(&stable_id, context)? else {
                anyhow::bail!("pointer not found: {stable_id}");
            };
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "stable_id": stable_id,
                        "text": text,
                    }))?
                );
            } else {
                println!("{text}");
            }
        }
        Command::Diff {
            project,
            since,
            json,
        } => {
            let Some(change) = service.diff(&project, since)? else {
                anyhow::bail!("project or snapshot not found: {project}");
            };
            if json {
                println!("{}", serde_json::to_string_pretty(&change)?);
            } else if change.is_empty() {
                println!("no changes");
            } else {
                for id in &change.work_items_added {
                    println!("+ task {id}");
                }
                for id in &change.work_items_removed {
                    println!("- task {id}");
                }
                for c in &change.work_items_changed {
                    println!("~ task {} {} -> {}", c.id, c.from_status, c.to_status);
                }
                for id in &change.artifacts_added {
                    println!("+ artifact {id}");
                }
                for id in &change.artifacts_removed {
                    println!("- artifact {id}");
                }
                for id in &change.artifacts_changed {
                    println!("~ artifact {id}");
                }
                for a in &change.anomalies_added {
                    println!("+ anomaly {a}");
                }
                for a in &change.anomalies_removed {
                    println!("- anomaly {a}");
                }
            }
        }
        Command::Audit { limit } => {
            for (ts, target, reason, result) in service.store().audit_log(limit)? {
                println!("{ts}  {target}  {reason}  -> {result}");
            }
        }
        Command::Migrate { action } => match action {
            MigrateAction::Plan { project, json } => {
                let plan = service.migrate_plan(&project)?;
                if json {
                    println!("{}", serde_json::to_string_pretty(&plan)?);
                } else {
                    print_plan(&plan);
                }
                if !plan.migratable {
                    std::process::exit(1);
                }
            }
            MigrateAction::Apply {
                project,
                plan_hash,
                yes,
                allow_dirty,
                force_unlock,
                json,
            } => {
                let plan = service.migrate_plan(&project)?;
                if !json {
                    print_plan(&plan);
                }
                if !plan.migratable {
                    eprintln!(
                        "不可迁移：{}",
                        plan.blocked_reason.unwrap_or_else(|| "未知原因".into())
                    );
                    std::process::exit(1);
                }
                if !yes {
                    eprintln!("迁移会删除文件。确认后加 --yes 重新执行。");
                    std::process::exit(2);
                }
                let expected = plan_hash.unwrap_or_else(|| plan.dry_run_hash.clone());
                let result =
                    service.migrate_apply(&project, Some(&expected), allow_dirty, force_unlock)?;
                if json {
                    println!("{}", serde_json::to_string_pretty(&result)?);
                } else {
                    print_result(&result);
                }
                if result.state == trellis_card_core::migrate::STATE_PARTIAL {
                    std::process::exit(5);
                }
            }
            MigrateAction::Verify {
                project,
                migration,
                json,
            } => {
                let report = service.migrate_verify(&project, migration.as_deref())?;
                if json {
                    println!("{}", serde_json::to_string_pretty(&report)?);
                } else {
                    print_verify(&report);
                }
                if !report.ok {
                    std::process::exit(6);
                }
            }
            MigrateAction::Revert {
                project,
                migration,
                yes,
                force_unlock,
                json,
            } => {
                if !yes {
                    let status = service.migrate_status(&project)?;
                    if json {
                        println!("{}", serde_json::to_string_pretty(&status)?);
                    } else {
                        print_status(&status);
                    }
                    eprintln!("回滚会覆盖迁移前文件。确认后加 --yes 重新执行。");
                    std::process::exit(2);
                }
                let result =
                    service.migrate_revert(&project, migration.as_deref(), force_unlock)?;
                if json {
                    println!("{}", serde_json::to_string_pretty(&result)?);
                } else {
                    print_result(&result);
                }
            }
            MigrateAction::Status { project, json } => {
                let status = service.migrate_status(&project)?;
                if json {
                    println!("{}", serde_json::to_string_pretty(&status)?);
                } else {
                    print_status(&status);
                }
            }
            MigrateAction::List { json } => {
                let list = service.migrate_list()?;
                if json {
                    println!("{}", serde_json::to_string_pretty(&list)?);
                } else if list.is_empty() {
                    println!("no migrations recorded");
                } else {
                    for s in &list {
                        println!(
                            "{:<10} {:<24} {}",
                            s.state,
                            s.migration_id.as_deref().unwrap_or("-"),
                            s.project_id
                        );
                    }
                }
            }
        },
        Command::McpConfig { host, db } => print_mcp_config(&host, db)?,
    }
    Ok(())
}

fn print_plan(plan: &trellis_card_core::migrate::MigrationPlan) {
    println!("迁移计划  {}", plan.project_path);
    println!(
        "  生态 {}  mini-trellis {}",
        plan.ecosystem, plan.tool_version
    );
    println!(
        "  快照 {} 个文件 / {} 字节；排除敏感文件 {} 个",
        plan.snapshot_files, plan.snapshot_bytes, plan.excluded_sensitive
    );
    println!(
        "  任务归并 {}（活跃 {}，归档 {}）；任务根文件离开主题 {}",
        plan.tasks.converged, plan.tasks.active, plan.tasks.archived, plan.tasks.root_files_left
    );
    println!("  将删除 {} 项：", plan.deletes.len());
    for item in &plan.deletes {
        println!("    - {item}");
    }
    if !plan.replaces.is_empty() {
        println!("  将替换：");
        for item in &plan.replaces {
            println!("    ~ {item}");
        }
    }
    if !plan.host_updates.is_empty() {
        println!("  宿主配置更新：");
        for item in &plan.host_updates {
            println!("    ~ {item}");
        }
    }
    for warning in &plan.warnings {
        println!("  ! {warning}");
    }
    if let Some(reason) = &plan.blocked_reason {
        println!("  阻断：{reason}");
    }
    println!("  dry-run hash {}", plan.dry_run_hash);
}

fn print_result(result: &trellis_card_core::migrate::MigrationResult) {
    println!(
        "迁移 {}  状态 {}  退出码 {}",
        result.migration_id, result.state, result.exit_code
    );
    if !result.stdout_tail.trim().is_empty() {
        println!("--- stdout ---\n{}", result.stdout_tail.trim_end());
    }
    if !result.stderr_tail.trim().is_empty() {
        println!("--- stderr ---\n{}", result.stderr_tail.trim_end());
    }
    print_verify(&result.verify);
    if !result.conflicts.is_empty() {
        println!("冲突保全 {} 项：", result.conflicts.len());
        for path in &result.conflicts {
            println!("    {path}");
        }
    }
}

fn print_verify(report: &trellis_card_core::migrate::VerifyReport) {
    println!(
        "校验 {}  检查 {} 项  缺失 {}  不一致 {}  额外 {}",
        if report.ok { "通过" } else { "失败" },
        report.checked,
        report.missing.len(),
        report.mismatched.len(),
        report.extra.len()
    );
    for path in &report.missing {
        println!("    缺失 {path}");
    }
    for path in &report.mismatched {
        println!("    不一致 {path}");
    }
    for path in &report.extra {
        println!("    额外 {path}");
    }
    for note in &report.notes {
        println!("    · {note}");
    }
}

fn print_status(status: &trellis_card_core::migrate::MigrationStatus) {
    println!(
        "{}  state={}  migration={}  可迁移={} 可回滚={} 冲突={}",
        status.project_id,
        status.state,
        status.migration_id.as_deref().unwrap_or("-"),
        status.can_apply,
        status.can_revert,
        status.conflicts
    );
    if let Some(path) = &status.backup_path {
        println!("  备份 {path}");
    }
}

fn print_mcp_config(host: &str, db: Option<PathBuf>) -> Result<()> {
    let exe = std::env::current_exe()?;
    let mcp = exe.with_file_name(if cfg!(windows) {
        "tcard-mcp.exe"
    } else {
        "tcard-mcp"
    });
    let db_path = db.unwrap_or_else(trellis_card_core::db::default_db_path);
    match host {
        "claude" | "generic" => {
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "mcpServers": {
                        "trellis-card": {
                            "command": mcp,
                            "args": [db_path]
                        }
                    }
                }))?
            );
        }
        "codex" => {
            println!(
                "[mcp_servers.trellis-card]\ncommand = {:?}\nargs = [{:?}]",
                mcp.to_string_lossy(),
                db_path.to_string_lossy()
            );
        }
        other => anyhow::bail!("unknown host: {other}"),
    }
    Ok(())
}
