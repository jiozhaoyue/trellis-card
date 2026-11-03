use anyhow::Result;
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::PathBuf;
use trellis_card_core::service::Service;

const PROTOCOL_VERSION: &str = "2024-11-05";

fn main() -> Result<()> {
    let db = std::env::args()
        .nth(1)
        .filter(|a| !a.starts_with('-'))
        .map(PathBuf::from)
        .or_else(|| std::env::var("TRELLIS_CARD_DB").ok().map(PathBuf::from));
    let service = match db {
        Some(path) => Service::open(&path)?,
        None => Service::open_default()?,
    };
    serve(&service)
}

fn serve(service: &Service) -> Result<()> {
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let Ok(request) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let id = request.get("id").cloned().unwrap_or(Value::Null);
        let method = request
            .get("method")
            .and_then(Value::as_str)
            .unwrap_or_default();

        // Notifications carry no response.
        if id.is_null() {
            continue;
        }

        let response = match method {
            "initialize" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": PROTOCOL_VERSION,
                    "capabilities": { "tools": {} },
                    "serverInfo": { "name": "tcard-mcp", "version": env!("CARGO_PKG_VERSION") }
                }
            }),
            "ping" => json!({ "jsonrpc": "2.0", "id": id, "result": {} }),
            "tools/list" => json!({ "jsonrpc": "2.0", "id": id, "result": { "tools": tools() } }),
            "tools/call" => {
                let params = request.get("params").cloned().unwrap_or(Value::Null);
                match call_tool(service, &params) {
                    Ok(text) => json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": { "content": [{ "type": "text", "text": text }], "isError": false }
                    }),
                    Err(err) => json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": { "content": [{ "type": "text", "text": err.to_string() }], "isError": true }
                    }),
                }
            }
            _ => json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": -32601, "message": format!("unknown method: {method}") }
            }),
        };
        writeln!(stdout, "{}", serde_json::to_string(&response)?)?;
        stdout.flush()?;
    }
    Ok(())
}

fn tools() -> Value {
    json!([
        {
            "name": "tcard_list",
            "description": "List the machine, a project, or a single work item. Defaults to the machine layer.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "layer": { "type": "string", "enum": ["machine", "project", "item"], "default": "machine" },
                    "project": { "type": "string", "description": "Project path or name (layers project/item)" },
                    "task": { "type": "string", "description": "Work item id (layer item)" },
                    "budget": { "type": "number", "description": "Token budget override" }
                }
            }
        },
        {
            "name": "tcard_fact",
            "description": "Return structured facts and pointers for one work item, without its body text.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "task": { "type": "string" },
                    "project": { "type": "string" }
                },
                "required": ["task"]
            }
        },
        {
            "name": "tcard_pointer",
            "description": "Read a bounded excerpt for an artifact pointer. Returns text around the anchor, not the whole file.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "stable_id": { "type": "string", "description": "Artifact id, e.g. trellis:t1:prd" },
                    "context": { "type": "number", "description": "Lines of context on each side", "default": 40 }
                },
                "required": ["stable_id"]
            }
        },
        {
            "name": "tcard_diff",
            "description": "Compare the latest snapshot with the previous one, or with a given snapshot id.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": { "type": "string" },
                    "since": { "type": "number", "description": "Snapshot id to diff against" }
                },
                "required": ["project"]
            }
        },
        {
            "name": "tcard_migrate_plan",
            "description": "Preview the official mini-trellis migrate plan. Read-only.",
            "inputSchema": {
                "type": "object",
                "properties": { "project": { "type": "string" } },
                "required": ["project"]
            }
        },
        {
            "name": "tcard_migrate_status",
            "description": "Show migration state for one project.",
            "inputSchema": {
                "type": "object",
                "properties": { "project": { "type": "string" } },
                "required": ["project"]
            }
        },
        {
            "name": "tcard_migrate_list",
            "description": "List every recorded migration.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "tcard_migrate_apply",
            "description": "Snapshot, then run the official mini-trellis migrate command. Requires confirm=true.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": { "type": "string" },
                    "plan_hash": { "type": "string" },
                    "confirm": { "type": "boolean" },
                    "allow_dirty": { "type": "boolean" },
                    "force_unlock": { "type": "boolean" }
                },
                "required": ["project", "confirm"]
            }
        },
        {
            "name": "tcard_migrate_revert",
            "description": "Restore the pre-migration snapshot with conflict preservation. Requires confirm=true.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": { "type": "string" },
                    "migration": { "type": "string" },
                    "confirm": { "type": "boolean" },
                    "force_unlock": { "type": "boolean" }
                },
                "required": ["project", "confirm"]
            }
        },
        {
            "name": "tcard_migrate_verify",
            "description": "Verify a migration snapshot and the current tree.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": { "type": "string" },
                    "migration": { "type": "string" }
                },
                "required": ["project"]
            }
        }
    ])
}

fn call_tool(service: &Service, params: &Value) -> Result<String> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let args = params.get("arguments").cloned().unwrap_or(json!({}));

    match name {
        "tcard_list" => {
            let layer = args
                .get("layer")
                .and_then(Value::as_str)
                .unwrap_or("machine");
            let budget = args.get("budget").and_then(Value::as_u64).map(|b| b as u32);
            match layer {
                "machine" => {
                    let view = service.list_machine(budget.unwrap_or(500))?;
                    Ok(serde_json::to_string_pretty(&view)?)
                }
                "project" => {
                    let project = args
                        .get("project")
                        .and_then(Value::as_str)
                        .ok_or_else(|| anyhow::anyhow!("project is required"))?;
                    let view = service
                        .project_view(project)?
                        .ok_or_else(|| anyhow::anyhow!("project not found: {project}"))?;
                    Ok(serde_json::to_string_pretty(&view)?)
                }
                "item" => {
                    let task = args
                        .get("task")
                        .and_then(Value::as_str)
                        .ok_or_else(|| anyhow::anyhow!("task is required"))?;
                    let found = match args.get("project").and_then(Value::as_str) {
                        Some(p) => service.fact(p, task)?,
                        None => service.find_item(task)?.map(|(_, v)| v),
                    };
                    let view = found.ok_or_else(|| anyhow::anyhow!("task not found: {task}"))?;
                    Ok(serde_json::to_string_pretty(&view)?)
                }
                other => Err(anyhow::anyhow!("unknown layer: {other}")),
            }
        }
        "tcard_fact" => {
            let task = args
                .get("task")
                .and_then(Value::as_str)
                .ok_or_else(|| anyhow::anyhow!("task is required"))?;
            let found = match args.get("project").and_then(Value::as_str) {
                Some(p) => service.fact(p, task)?,
                None => service.find_item(task)?.map(|(_, v)| v),
            };
            let view = found.ok_or_else(|| anyhow::anyhow!("task not found: {task}"))?;
            Ok(serde_json::to_string_pretty(&view)?)
        }
        "tcard_pointer" => {
            let stable_id = args
                .get("stable_id")
                .and_then(Value::as_str)
                .ok_or_else(|| anyhow::anyhow!("stable_id is required"))?;
            let context = args.get("context").and_then(Value::as_u64).unwrap_or(40) as usize;
            let text = service
                .pointer_text(stable_id, context)?
                .ok_or_else(|| anyhow::anyhow!("pointer not found: {stable_id}"))?;
            Ok(json!({ "stable_id": stable_id, "text": text }).to_string())
        }
        "tcard_diff" => {
            let project = args
                .get("project")
                .and_then(Value::as_str)
                .ok_or_else(|| anyhow::anyhow!("project is required"))?;
            let since = args.get("since").and_then(Value::as_u64).map(|v| v as i64);
            let change = service
                .diff(project, since)?
                .ok_or_else(|| anyhow::anyhow!("project or snapshot not found: {project}"))?;
            Ok(serde_json::to_string_pretty(&change)?)
        }
        "tcard_migrate_plan" => {
            let project = required_str(&args, "project")?;
            Ok(serde_json::to_string_pretty(
                &service.migrate_plan(project)?,
            )?)
        }
        "tcard_migrate_status" => {
            let project = required_str(&args, "project")?;
            Ok(serde_json::to_string_pretty(
                &service.migrate_status(project)?,
            )?)
        }
        "tcard_migrate_list" => {
            let list = service.migrate_list()?;
            Ok(serde_json::to_string_pretty(
                &json!({ "migrations": list }),
            )?)
        }
        "tcard_migrate_apply" => {
            require_confirm(&args)?;
            let project = required_str(&args, "project")?;
            let plan_hash = args.get("plan_hash").and_then(Value::as_str);
            let allow_dirty = args
                .get("allow_dirty")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let force_unlock = args
                .get("force_unlock")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let result = service.migrate_apply(project, plan_hash, allow_dirty, force_unlock)?;
            Ok(serde_json::to_string_pretty(&result)?)
        }
        "tcard_migrate_revert" => {
            require_confirm(&args)?;
            let project = required_str(&args, "project")?;
            let migration = args.get("migration").and_then(Value::as_str);
            let force_unlock = args
                .get("force_unlock")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let result = service.migrate_revert(project, migration, force_unlock)?;
            Ok(serde_json::to_string_pretty(&result)?)
        }
        "tcard_migrate_verify" => {
            let project = required_str(&args, "project")?;
            let migration = args.get("migration").and_then(Value::as_str);
            Ok(serde_json::to_string_pretty(
                &service.migrate_verify(project, migration)?,
            )?)
        }
        other => Err(anyhow::anyhow!("unknown tool: {other}")),
    }
}

fn required_str<'a>(args: &'a Value, key: &str) -> Result<&'a str> {
    args.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow::anyhow!("{key} is required"))
}

fn require_confirm(args: &Value) -> Result<()> {
    if args.get("confirm").and_then(Value::as_bool) == Some(true) {
        Ok(())
    } else {
        Err(anyhow::anyhow!(
            "写操作需要显式传 confirm=true；请先调用 tcard_migrate_plan 审阅"
        ))
    }
}
