use super::{artifact, latest_time, walk_files, Collected};
use crate::contract::{Anomaly, AnomalyKind, ArtifactKind, MemoryArtifact, Pointer, WorkItem};
use serde_json::Value;
use std::path::Path;

pub fn collect(root: &Path) -> Collected {
    let tasks_dir = root.join(".trellis").join("tasks");
    let mut out = Collected::default();
    if !tasks_dir.is_dir() {
        return out;
    }

    let mut all_files: Vec<(std::path::PathBuf, std::time::SystemTime)> = Vec::new();

    let mut entries: Vec<_> = std::fs::read_dir(&tasks_dir)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .collect();
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let dir = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let task_json = dir.join("task.json");
        let Some(meta) = read_task(&task_json) else {
            continue;
        };

        let id = meta
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or(&name)
            .to_string();
        let title = meta
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or(&id)
            .to_string();
        let status = meta
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("unknown")
            .to_string();
        let assignee = meta
            .get("assignee")
            .and_then(Value::as_str)
            .map(str::to_string);
        let created = meta
            .get("createdAt")
            .and_then(Value::as_str)
            .map(str::to_string);
        let updated = meta
            .get("updatedAt")
            .and_then(Value::as_str)
            .or_else(|| meta.get("completedAt").and_then(Value::as_str))
            .map(str::to_string);

        if status == "archived" {
            out.counts.tasks_archived += 1;
            continue;
        }
        out.counts.tasks_active += 1;

        let prefix = format!("trellis:{id}");
        let mut artifacts: Vec<MemoryArtifact> = Vec::new();
        for (file, name, kind) in [
            ("prd.md", "prd", ArtifactKind::Prd),
            ("design.md", "design", ArtifactKind::Design),
            ("implement.md", "implement", ArtifactKind::Implement),
            ("check.jsonl", "check", ArtifactKind::Check),
        ] {
            if let Some(a) = artifact(root, &dir.join(file), kind, &prefix, name) {
                artifacts.push(a);
            }
        }
        for (file, _) in walk_files(root, &dir.join("research"), |p| {
            p.extension().and_then(|e| e.to_str()) == Some("md")
        }) {
            let stem = file
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "note".to_string());
            if let Some(a) = artifact(
                root,
                &file,
                ArtifactKind::Research,
                &prefix,
                &format!("research:{stem}"),
            ) {
                out.counts.research += 1;
                artifacts.push(a);
            }
        }

        // PRD placeholder detection: missing file, or Requirements/Acceptance left as TBD.
        let prd_path = dir.join("prd.md");
        match std::fs::read_to_string(&prd_path) {
            Err(_) => out.anomalies.push(Anomaly {
                kind: AnomalyKind::PrdPlaceholder,
                message: format!("任务 {id} 缺少 prd.md"),
                pointer: Some(Pointer::new(
                    format!("{prefix}:prd"),
                    crate::util::relative_pointer_path(root, &prd_path),
                )),
            }),
            Ok(text) => {
                let tbd = text
                    .lines()
                    .filter(|l| {
                        let t = l.trim().to_ascii_uppercase();
                        t.starts_with("- TBD") || t == "TBD" || t.starts_with("TBD ")
                    })
                    .count();
                if tbd > 0 {
                    out.anomalies.push(Anomaly {
                        kind: AnomalyKind::PrdPlaceholder,
                        message: format!("任务 {id} 的 PRD 仍有 {tbd} 处 TBD 占位"),
                        pointer: Some(
                            Pointer::new(
                                format!("{prefix}:prd"),
                                crate::util::relative_pointer_path(root, &prd_path),
                            )
                            .with_anchor("Requirements".to_string()),
                        ),
                    });
                }
            }
        }

        if status == "completed" {
            out.anomalies.push(Anomaly {
                kind: AnomalyKind::UnarchivedCompleted,
                message: format!("任务 {id} 已完成但仍在活跃树，应当归档"),
                pointer: Some(Pointer::new(
                    format!("{prefix}:task"),
                    crate::util::relative_pointer_path(root, &task_json),
                )),
            });
        }

        for a in &artifacts {
            if let Ok(meta) = std::fs::metadata(root.join(&a.pointer.path)) {
                if let Ok(m) = meta.modified() {
                    all_files.push((root.join(&a.pointer.path), m));
                }
            }
        }

        out.work_items.push(WorkItem {
            id,
            title,
            status,
            assignee,
            created,
            updated,
            artifacts,
        });
    }

    // Specs and journals are shared across the project, not per task.
    let specs = walk_files(root, &root.join(".trellis").join("spec"), |p| {
        p.extension().and_then(|e| e.to_str()) == Some("md")
    });
    out.counts.specs = specs.len() as u32;
    all_files.extend(specs.iter().cloned());

    let journals = walk_files(root, &root.join(".trellis").join("workspace"), |p| {
        p.file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.starts_with("journal") && n.ends_with(".md"))
            .unwrap_or(false)
    });
    out.counts.journals = journals.len() as u32;
    all_files.extend(journals.iter().cloned());

    // Spec / journal 是仓级共享条目，必须作为真实条目暴露，否则 UI 无法展示。
    for (file, _) in &specs {
        let rel = crate::util::relative_pointer_path(root, file);
        if let Some(a) = artifact(root, file, ArtifactKind::Spec, "trellis:spec", &rel) {
            out.artifacts.push(a);
        }
    }
    for (file, _) in &journals {
        let rel = crate::util::relative_pointer_path(root, file);
        if let Some(a) = artifact(root, file, ArtifactKind::Journal, "trellis:journal", &rel) {
            out.artifacts.push(a);
        }
    }
    // research 属于具体任务，但仓级视图需要聚合出来。
    let research_items: Vec<_> = out
        .work_items
        .iter()
        .flat_map(|w| w.artifacts.iter())
        .filter(|a| a.kind == ArtifactKind::Research)
        .cloned()
        .collect();
    out.artifacts.extend(research_items);

    out.last_activity = latest_time(&all_files);
    out
}

fn read_task(path: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}
