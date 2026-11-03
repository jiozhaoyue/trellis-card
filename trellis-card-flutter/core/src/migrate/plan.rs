use crate::migrate::command::CmdOutput;
use crate::migrate::snapshot::Scope;
use crate::migrate::{MigrationPlan, TaskSummary};
use crate::util::sha256_hex;

pub fn is_sensitive_name(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n == ".env"
        || n.starts_with(".env.")
        || n.ends_with(".key")
        || n.ends_with(".pem")
        || n.starts_with("credentials")
        || n.contains("token")
        || n.contains("secret")
}

#[derive(Debug, Clone, Default)]
pub struct ParsedPlan {
    pub deletes: Vec<String>,
    pub replaces: Vec<String>,
    pub host_updates: Vec<String>,
    pub tasks: TaskSummary,
    pub warnings: Vec<String>,
    pub blocked: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Section {
    None,
    Deletes,
    Replaces,
    Host,
}

pub fn parse_dry_run(text: &str) -> ParsedPlan {
    let mut parsed = ParsedPlan::default();
    let mut section = Section::None;

    for raw in text.lines() {
        let line = raw.trim_end();
        let trimmed = line.trim_start();

        if trimmed.starts_with("Will be deleted") {
            section = Section::Deletes;
            continue;
        }
        if trimmed.starts_with("Framework files to replace") {
            section = Section::Replaces;
            continue;
        }
        if trimmed.starts_with("Host integrations to update") {
            section = Section::Host;
            continue;
        }
        if trimmed.starts_with("Will be kept untouched")
            || trimmed.starts_with("Will be converged")
            || trimmed.starts_with("Repointing")
            || trimmed.starts_with("Dry run")
        {
            section = Section::None;
        }

        match section {
            Section::Deletes => {
                if let Some(item) = trimmed.strip_prefix("- ") {
                    parsed.deletes.push(clean_item(item));
                }
            }
            Section::Replaces => {
                if let Some(item) = trimmed.strip_prefix("~ ") {
                    parsed.replaces.push(clean_item(item));
                }
            }
            Section::Host => {
                if let Some(item) = trimmed.strip_prefix("~ ") {
                    parsed.host_updates.push(clean_item(item));
                }
            }
            Section::None => {}
        }

        if trimmed.starts_with("⚠") || trimmed.contains("Deletion is permanent") {
            let w = trimmed.trim_start_matches('⚠').trim().to_string();
            if !w.is_empty() {
                parsed.warnings.push(w);
            }
        }
        if trimmed.contains("stops before touching") || trimmed.contains("collision") {
            parsed.blocked = Some(trimmed.to_string());
        }
        if trimmed.starts_with("Will be converged into") {
            let nums: Vec<u32> = trimmed
                .split(|c: char| !c.is_ascii_digit())
                .filter(|s| !s.is_empty())
                .filter_map(|s| s.parse().ok())
                .collect();
            if nums.len() >= 3 {
                parsed.tasks = TaskSummary {
                    converged: nums[0],
                    active: nums[1],
                    archived: nums[2],
                    root_files_left: 0,
                };
            }
        }
        if trimmed.contains("item(s)") && trimmed.contains("leave the topics") {
            if let Some(n) = first_number(trimmed) {
                parsed.tasks.root_files_left = n;
            }
        }
    }

    parsed
}

fn first_number(s: &str) -> Option<u32> {
    let digits: String = s
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse().ok()
}

fn clean_item(item: &str) -> String {
    // Drop trailing explanations such as "  (replace this file; ...)".
    let item = item.trim();
    match item.find("  (") {
        Some(i) => item[..i].trim().to_string(),
        None => item.to_string(),
    }
}

pub fn build_plan(
    project_id: &str,
    project_path: &str,
    ecosystem: &str,
    dry: &CmdOutput,
    tool_version: &str,
    scope: &Scope,
) -> MigrationPlan {
    let text = format!("{}\n{}", dry.stdout, dry.stderr);
    let parsed = parse_dry_run(&text);
    let ecosystem_ok = matches!(ecosystem, "trellis" | "both");
    let mut warnings = parsed.warnings.clone();
    if !dry.ok() {
        warnings.push(format!(
            "mini-trellis migrate --dry-run 退出码 {}",
            dry.code
        ));
    }

    let blocked_reason = if !dry.ok() {
        Some(tail(&text, 800))
    } else if !ecosystem_ok {
        Some(format!(
            "当前生态为 {ecosystem}，只有 trellis / both 可迁移"
        ))
    } else {
        parsed.blocked.clone()
    };

    MigrationPlan {
        project_id: project_id.to_string(),
        project_path: project_path.to_string(),
        ecosystem: ecosystem.to_string(),
        migratable: blocked_reason.is_none() && dry.ok(),
        blocked_reason,
        tool_version: tool_version.to_string(),
        dry_run_hash: sha256_hex(text.as_bytes()),
        dry_run_text: text,
        deletes: parsed.deletes,
        replaces: parsed.replaces,
        host_updates: parsed.host_updates,
        tasks: parsed.tasks,
        snapshot_files: scope.files.len() as u32,
        snapshot_bytes: scope.total_bytes(),
        excluded_sensitive: scope.excluded_sensitive,
        warnings,
    }
}

pub fn tail(text: &str, max: usize) -> String {
    if text.len() <= max {
        text.to_string()
    } else {
        let mut start = text.len() - max;
        while start < text.len() && !text.is_char_boundary(start) {
            start += 1;
        }
        format!("…{}", &text[start..])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
mini-trellis migrate plan

Will be deleted (3):
  - .trellis/scripts/task.py
  - .trellis/workflow.md
  - .trellis/.version  (stops the Trellis CLI offering to update this project back)

Framework files to replace:
  ~ .trellis/config.yaml  (replace this file; re-apply local edits after migrating)

Host integrations to update:
  ~ .codex/  (replace Trellis assets for Codex; merge configuration)
  ~ AGENTS.md  (replace the Trellis block; text outside it is kept)

Will be kept untouched:
  = .trellis/spec/

Will be converged into .trellis/research/ (9 task(s): 1 active, 8 archived):
  - 48 item(s), 238 KB leave the topics:

⚠ Deletion is permanent: migrate makes no backup. Commit or copy anything you may want back first.
"#;

    #[test]
    fn parses_sections() {
        let p = parse_dry_run(SAMPLE);
        assert_eq!(p.deletes.len(), 3);
        assert_eq!(p.deletes[2], ".trellis/.version");
        assert_eq!(p.replaces, vec![".trellis/config.yaml"]);
        assert_eq!(p.host_updates.len(), 2);
        assert_eq!(p.tasks.converged, 9);
        assert_eq!(p.tasks.active, 1);
        assert_eq!(p.tasks.archived, 8);
        assert_eq!(p.tasks.root_files_left, 48);
        assert!(!p.warnings.is_empty());
    }

    #[test]
    fn sensitive_names() {
        assert!(is_sensitive_name(".env"));
        assert!(is_sensitive_name("server.pem"));
        assert!(is_sensitive_name("credentials.json"));
        assert!(is_sensitive_name("my-token.txt"));
        assert!(!is_sensitive_name("task.py"));
    }

    #[test]
    fn blocked_plan_for_non_trellis() {
        let dry = CmdOutput {
            code: 0,
            stdout: SAMPLE.to_string(),
            stderr: String::new(),
        };
        let plan = build_plan(
            "id",
            "path",
            "mini-trellis",
            &dry,
            "0.3.2",
            &Scope::default(),
        );
        assert!(!plan.migratable);
        assert!(plan.blocked_reason.unwrap().contains("mini-trellis"));
    }
}
