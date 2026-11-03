use anyhow::{bail, Context, Result};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Debug, Clone)]
pub struct CmdOutput {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl CmdOutput {
    pub fn ok(&self) -> bool {
        self.code == 0
    }
}

#[derive(Debug, Clone)]
pub struct Invocation {
    program: PathBuf,
    prefix: Vec<OsString>,
}

impl Invocation {
    fn run(&self, args: &[&str], cwd: &Path) -> Result<CmdOutput> {
        let mut cmd = Command::new(&self.program);
        cmd.args(&self.prefix)
            .args(args)
            .current_dir(cwd)
            .stdin(Stdio::null());
        let out = cmd
            .output()
            .with_context(|| format!("执行失败：{}", self.program.display()))?;
        Ok(CmdOutput {
            code: out.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&out.stdout).to_string(),
            stderr: String::from_utf8_lossy(&out.stderr).to_string(),
        })
    }
}

fn path_candidates(name: &str) -> Vec<OsString> {
    if cfg!(windows) {
        vec![
            OsString::from(format!("{name}.exe")),
            OsString::from(format!("{name}.cmd")),
            OsString::from(format!("{name}.bat")),
            OsString::from(name),
        ]
    } else {
        vec![OsString::from(name)]
    }
}

pub fn which(name: &str) -> Option<PathBuf> {
    let paths = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&paths) {
        for candidate in path_candidates(name) {
            let path = dir.join(candidate);
            if path.is_file() {
                return Some(path);
            }
        }
    }
    None
}

/// Locate mini-trellis: explicit override first, then PATH.
pub fn resolve_mini_trellis() -> Result<Invocation> {
    let shim = if let Ok(explicit) = std::env::var("TCARD_MINI_TRELLIS") {
        let p = PathBuf::from(explicit);
        if !p.is_file() {
            bail!("TCARD_MINI_TRELLIS 指向的文件不存在：{}", p.display());
        }
        p
    } else {
        which("mini-trellis").context(
            "未找到 mini-trellis。请先运行 `npm install -g mini-trellis`，或设置 TCARD_MINI_TRELLIS 指向可执行文件。",
        )?
    };

    // A Windows .cmd shim wraps a Node entrypoint. Calling Node directly avoids
    // cmd.exe quoting pitfalls for paths with spaces.
    if cfg!(windows)
        && matches!(
            shim.extension().and_then(|e| e.to_str()),
            Some("cmd" | "bat")
        )
    {
        if let Some(parent) = shim.parent() {
            let js = parent
                .join("node_modules")
                .join("mini-trellis")
                .join("bin")
                .join("mini-trellis.js");
            if js.is_file() {
                let node = which("node").unwrap_or_else(|| PathBuf::from("node"));
                return Ok(Invocation {
                    program: node,
                    prefix: vec![js.into_os_string()],
                });
            }
        }
        return Ok(Invocation {
            program: PathBuf::from("cmd"),
            prefix: vec![OsString::from("/C"), shim.into_os_string()],
        });
    }

    Ok(Invocation {
        program: shim,
        prefix: Vec::new(),
    })
}

pub fn mini_trellis_version(cwd: &Path) -> Result<String> {
    let inv = resolve_mini_trellis()?;
    let out = inv.run(&["--version"], cwd)?;
    let text = if out.stdout.trim().is_empty() {
        out.stderr.trim()
    } else {
        out.stdout.trim()
    };
    if text.is_empty() {
        bail!("mini-trellis --version 没有输出");
    }
    Ok(text.lines().next().unwrap_or(text).trim().to_string())
}

pub fn mini_trellis_dry_run(project: &Path) -> Result<CmdOutput> {
    let inv = resolve_mini_trellis()?;
    inv.run(&["migrate", "--dry-run"], project)
}

pub fn mini_trellis_migrate(project: &Path) -> Result<CmdOutput> {
    let inv = resolve_mini_trellis()?;
    inv.run(&["migrate", "-y"], project)
}

pub fn mini_trellis_doctor(project: &Path) -> Result<CmdOutput> {
    let inv = resolve_mini_trellis()?;
    inv.run(&["doctor", "--json"], project)
}

pub fn resolve_python() -> Option<PathBuf> {
    if let Ok(explicit) = std::env::var("TCARD_PYTHON") {
        let p = PathBuf::from(explicit);
        if p.is_file() {
            return Some(p);
        }
    }
    which("python")
        .or_else(|| which("python3"))
        .or_else(|| which("py"))
}

/// Ask the project's own Trellis CLI whether it recognizes the task tree again.
pub fn trellis_task_count(project: &Path) -> Result<Option<u32>> {
    let script = project.join(".trellis").join("scripts").join("task.py");
    if !script.is_file() {
        return Ok(None);
    }
    let Some(python) = resolve_python() else {
        return Ok(None);
    };
    let out = Command::new(python)
        .arg(&script)
        .arg("list")
        .arg("--json")
        .current_dir(project)
        .stdin(Stdio::null())
        .output()
        .context("执行 task.py list --json 失败")?;
    if !out.status.success() {
        return Ok(None);
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let value: serde_json::Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(_) => return Ok(None),
    };
    let count = value.as_array().map(|a| a.len() as u32).or_else(|| {
        value
            .get("tasks")
            .and_then(|t| t.as_array())
            .map(|a| a.len() as u32)
    });
    Ok(count)
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GitInfo {
    pub head: Option<String>,
    pub dirty: bool,
}

pub fn git_info(project: &Path) -> GitInfo {
    let mut info = GitInfo::default();
    if let Ok(out) = Command::new("git")
        .arg("-C")
        .arg(project)
        .arg("rev-parse")
        .arg("HEAD")
        .stdin(Stdio::null())
        .output()
    {
        if out.status.success() {
            info.head = Some(String::from_utf8_lossy(&out.stdout).trim().to_string());
        }
    }
    if let Ok(out) = Command::new("git")
        .arg("-C")
        .arg(project)
        .arg("status")
        .arg("--porcelain")
        .stdin(Stdio::null())
        .output()
    {
        if out.status.success() && !out.stdout.is_empty() {
            info.dirty = true;
        }
    }
    info
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn which_finds_a_shell_tool() {
        // `git` is a hard requirement for this project's own workflow.
        assert!(which("git").is_some());
    }

    #[test]
    fn git_info_reports_a_repository() {
        let cwd = std::env::current_dir().unwrap();
        let info = git_info(&cwd);
        assert!(info.head.is_some(), "expected a git HEAD in the workspace");
    }
}
