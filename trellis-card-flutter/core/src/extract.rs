use crate::contract::{
    Layer, LayerView, ProjectBrief, ProjectDetail, ProjectSummary, WorkItem, Workspace,
    WorkspaceStats,
};
use crate::util::{estimate_tokens, hostname, now_rfc3339, os_name};

pub const MACHINE_BUDGET: u32 = 500;
pub const PROJECT_BUDGET: u32 = 1500;
pub const ITEM_BUDGET: u32 = 800;

pub fn machine_view(projects: Vec<ProjectSummary>, budget: u32) -> LayerView<Workspace> {
    let total_projects = projects.len() as u32;
    let total_mirrors = projects.iter().filter(|p| p.is_mirror).count() as u32;
    let total_tasks: u32 = projects.iter().map(|p| p.counts.tasks_active).sum();
    let total_anomalies: u32 = projects.iter().map(|p| p.anomalies.len() as u32).sum();

    let mut items: Vec<ProjectBrief> = projects.iter().map(ProjectBrief::from_summary).collect();
    items.sort_by(|a, b| {
        b.anomalies
            .cmp(&a.anomalies)
            .then_with(|| b.last_activity.cmp(&a.last_activity))
            .then_with(|| a.path.cmp(&b.path))
    });

    let mut omitted = 0u32;
    loop {
        let ws = Workspace {
            hostname: hostname(),
            os: os_name(),
            generated_at: now_rfc3339(),
            projects: items.clone(),
            stats: WorkspaceStats {
                projects: total_projects,
                mirrors: total_mirrors,
                active_tasks: total_tasks,
                anomalies: total_anomalies,
            },
        };
        let measured = serde_json::to_string(&ws)
            .map(|s| estimate_tokens(&s))
            .unwrap_or(u32::MAX);
        if budget == 0 || measured <= budget || items.is_empty() {
            return LayerView {
                layer: Layer::Machine,
                token_estimate: measured,
                budget,
                truncated: omitted > 0,
                omitted,
                data: ws,
            };
        }
        items.pop();
        omitted += 1;
    }
}

pub fn project_view(detail: ProjectDetail, budget: u32) -> LayerView<ProjectDetail> {
    let mut d = detail;
    d.work_items.sort_by(|a, b| {
        status_rank(&a.status)
            .cmp(&status_rank(&b.status))
            .then_with(|| a.id.cmp(&b.id))
    });
    d.artifacts.sort_by(|a, b| a.id.cmp(&b.id));

    let mut omitted = 0u32;
    loop {
        let measured = serde_json::to_string(&d)
            .map(|s| estimate_tokens(&s))
            .unwrap_or(u32::MAX);
        if budget == 0 || measured <= budget || (d.work_items.is_empty() && d.artifacts.is_empty())
        {
            return LayerView {
                layer: Layer::Project,
                token_estimate: measured,
                budget,
                truncated: omitted > 0,
                omitted,
                data: d,
            };
        }
        if !d.work_items.is_empty() {
            d.work_items.pop();
        } else {
            d.artifacts.pop();
        }
        omitted += 1;
    }
}

pub fn item_view(mut item: WorkItem, budget: u32) -> LayerView<WorkItem> {
    item.artifacts.sort_by(|a, b| a.id.cmp(&b.id));
    let mut omitted = 0u32;
    loop {
        let measured = serde_json::to_string(&item)
            .map(|s| estimate_tokens(&s))
            .unwrap_or(u32::MAX);
        if budget == 0 || measured <= budget || item.artifacts.is_empty() {
            return LayerView {
                layer: Layer::Item,
                token_estimate: measured,
                budget,
                truncated: omitted > 0,
                omitted,
                data: item,
            };
        }
        item.artifacts.pop();
        omitted += 1;
    }
}

fn status_rank(status: &str) -> u8 {
    match status {
        "in_progress" => 0,
        "active" => 1,
        "blocked" => 2,
        "planning" => 3,
        "completed" => 4,
        _ => 5,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::{Counts, Ecosystem};

    fn project(name: &str, anomalies: usize) -> ProjectSummary {
        ProjectSummary {
            id: name.to_string(),
            name: name.to_string(),
            path: name.to_string(),
            ecosystem: Ecosystem::Trellis,
            confidence: 1.0,
            is_mirror: false,
            mirror_of: None,
            last_activity: Some("2026-01-01T00:00:00Z".into()),
            counts: Counts {
                tasks_active: 2,
                ..Default::default()
            },
            anomalies: (0..anomalies)
                .map(|i| crate::contract::Anomaly {
                    kind: crate::contract::AnomalyKind::EmptySpec,
                    message: format!("a{i}"),
                    pointer: None,
                })
                .collect(),
        }
    }

    #[test]
    fn machine_view_trims_to_budget() {
        let projects = (0..60).map(|i| project(&format!("p{i}"), 1)).collect();
        let view = machine_view(projects, MACHINE_BUDGET);
        assert!(view.token_estimate <= MACHINE_BUDGET);
        assert!(view.truncated);
        assert!(view.data.projects.len() < 60);
        assert_eq!(view.data.stats.projects, 60);
    }

    #[test]
    fn machine_view_keeps_anomalous_projects_first() {
        let projects = vec![project("clean", 0), project("dirty", 3)];
        let view = machine_view(projects, 10_000);
        assert_eq!(view.data.projects[0].name, "dirty");
        assert!(!view.truncated);
    }
}
