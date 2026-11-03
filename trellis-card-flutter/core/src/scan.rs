use crate::adapters::{self, Collected};
use crate::contract::{Ecosystem, ProjectDetail, ProjectSummary};
use crate::util::normalize_path;
use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub const DEFAULT_PRUNE: &[&str] = &[
    "windows",
    "program files",
    "program files (x86)",
    "programdata",
    "system volume information",
    "$recycle.bin",
    "windowsapps",
    "node_modules",
    ".git",
    "target",
    "dist",
    "build",
    ".next",
    "__pycache__",
    "venv",
    ".venv",
    "appdata",
    ".cache",
    ".cargo",
    ".rustup",
    ".npm",
    ".pnpm-store",
    "site-packages",
    ".history",
];

#[derive(Debug, Clone)]
pub struct ScanOptions {
    pub roots: Vec<PathBuf>,
    pub max_depth: usize,
    pub follow_links: bool,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            roots: Vec::new(),
            max_depth: 6,
            follow_links: false,
        }
    }
}

#[derive(Debug, Default)]
pub struct ScanResult {
    pub projects: Vec<ProjectDetail>,
    pub scanned_dirs: u64,
    pub errors: u64,
}

/// One directory observation used for incremental scans.
/// `(lexical key, mtime in ms, subtree has no project)`.
pub type ScanCache = HashMap<String, (i64, bool)>;

pub fn default_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    #[cfg(windows)]
    {
        for letter in b'A'..=b'Z' {
            let drive = format!("{}:\\", letter as char);
            let p = PathBuf::from(&drive);
            if p.is_dir() {
                roots.push(p);
            }
        }
        for distro in wsl_distros() {
            for base in ["\\\\wsl$\\", "\\\\wsl.localhost\\"] {
                let p = PathBuf::from(format!("{base}{distro}\\"));
                if p.is_dir() {
                    roots.push(p);
                    break;
                }
            }
        }
    }
    #[cfg(not(windows))]
    {
        if let Ok(home) = std::env::var("HOME") {
            roots.push(PathBuf::from(home));
        }
        roots.push(PathBuf::from("/"));
    }
    roots
}

#[cfg(windows)]
pub fn wsl_distros() -> Vec<String> {
    let output = std::process::Command::new("wsl.exe")
        .args(["-l", "-q"])
        .output();
    let Ok(output) = output else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    decode_wsl_output(&output.stdout)
        .lines()
        .map(|l| l.trim().trim_start_matches('\u{feff}').to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

#[cfg(not(windows))]
pub fn wsl_distros() -> Vec<String> {
    Vec::new()
}

fn decode_wsl_output(bytes: &[u8]) -> String {
    if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
        let u16s: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&u16s);
    }
    let nul_ratio = if bytes.is_empty() {
        0.0
    } else {
        bytes.iter().filter(|b| **b == 0).count() as f64 / bytes.len() as f64
    };
    if nul_ratio > 0.28 {
        let u16s: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&u16s)
    } else {
        String::from_utf8_lossy(bytes).to_string()
    }
}

pub fn scan(opts: &ScanOptions) -> ScanResult {
    scan_with_cache(opts, &ScanCache::new()).0
}

/// Walk the roots, skipping directories that were previously empty and unchanged.
///
/// Returns the result plus the cache entries observed in this run.
pub fn scan_with_cache(
    opts: &ScanOptions,
    cache: &ScanCache,
) -> (ScanResult, Vec<(String, i64, bool)>) {
    let mut result = ScanResult::default();
    let mut seen: HashMap<String, ProjectDetail> = HashMap::new();
    let mut visited: Vec<(String, i64)> = Vec::new();

    for root in &opts.roots {
        if !root.is_dir() {
            continue;
        }
        let walker = WalkDir::new(root)
            .max_depth(opts.max_depth)
            .follow_links(opts.follow_links)
            .into_iter()
            .filter_entry(|e| {
                if is_pruned(e) {
                    return false;
                }
                if e.depth() == 0 {
                    return true;
                }
                let key = lexical_key(e.path());
                if let Some((cached_mtime, empty)) = cache.get(&key) {
                    if *empty {
                        if let Ok(meta) = e.metadata() {
                            if mtime_us(&meta) == *cached_mtime {
                                return false;
                            }
                        }
                    }
                }
                true
            });

        for entry in walker {
            let entry = match entry {
                Ok(e) => e,
                Err(_) => {
                    result.errors += 1;
                    continue;
                }
            };
            if !entry.file_type().is_dir() {
                continue;
            }
            result.scanned_dirs += 1;
            let dir = entry.path();
            if let Ok(meta) = entry.metadata() {
                visited.push((lexical_key(dir), mtime_us(&meta)));
            }
            if !dir.join(".trellis").is_dir() {
                continue;
            }
            let detection = adapters::detect(dir);
            if detection.ecosystem == Ecosystem::Unknown {
                continue;
            }
            let collected = adapters::collect(dir, detection.ecosystem);
            let canon = normalize_path(dir);
            let raw = lexical_key(dir);
            let is_mirror = !canon.eq_ignore_ascii_case(&raw);

            let detail = build_detail(dir, detection.ecosystem, detection.confidence, collected);

            match seen.entry(canon.clone()) {
                Entry::Vacant(v) => {
                    let mut d = detail;
                    d.summary.is_mirror = is_mirror;
                    d.summary.mirror_of = if is_mirror { Some(canon) } else { None };
                    v.insert(d);
                }
                Entry::Occupied(mut o) => {
                    // Keep the non-mirror copy as the primary when both are reached.
                    if o.get().summary.is_mirror && !is_mirror {
                        *o.get_mut() = detail;
                    }
                }
            }
        }
    }

    let mut ancestors: HashSet<String> = HashSet::new();
    for detail in seen.values() {
        let key = lexical_key(Path::new(&detail.summary.path));
        // A project directory itself must never be treated as empty.
        ancestors.insert(key.clone());
        ancestors.extend(ancestor_keys(&key));
    }
    let entries = visited
        .into_iter()
        .map(|(key, mtime)| {
            let empty = !ancestors.contains(&key);
            (key, mtime, empty)
        })
        .collect();

    result.projects = seen.into_values().collect();
    result
        .projects
        .sort_by(|a, b| a.summary.path.cmp(&b.summary.path));
    (result, entries)
}

fn is_pruned(entry: &walkdir::DirEntry) -> bool {
    if entry.depth() == 0 {
        return false;
    }
    let name = entry.file_name().to_string_lossy().to_lowercase();
    if name == ".trellis" {
        return true;
    }
    DEFAULT_PRUNE.iter().any(|p| name == *p)
}

fn lexical_key(p: &Path) -> String {
    let s = p.to_string_lossy().replace('/', "\\");
    if cfg!(windows) {
        s.to_lowercase()
    } else {
        s
    }
}

fn mtime_us(meta: &std::fs::Metadata) -> i64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_micros() as i64)
        .unwrap_or(0)
}

fn ancestor_keys(key: &str) -> Vec<String> {
    let sep = if cfg!(windows) { '\\' } else { '/' };
    let mut out = Vec::new();
    let mut cur = String::new();
    for part in key.split(sep) {
        if cur.is_empty() {
            cur.push_str(part);
        } else {
            out.push(cur.clone());
            cur.push(sep);
            cur.push_str(part);
        }
    }
    out
}

fn build_detail(
    root: &Path,
    ecosystem: Ecosystem,
    confidence: f32,
    collected: Collected,
) -> ProjectDetail {
    let name = root
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| root.to_string_lossy().to_string());
    let summary = ProjectSummary {
        id: normalize_path(root),
        name,
        path: root.to_string_lossy().to_string(),
        ecosystem,
        confidence,
        is_mirror: false,
        mirror_of: None,
        last_activity: collected.last_activity,
        counts: collected.counts,
        anomalies: collected.anomalies,
    };
    ProjectDetail {
        summary,
        work_items: collected.work_items,
        artifacts: collected.artifacts,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn opts(root: &Path) -> ScanOptions {
        ScanOptions {
            roots: vec![root.to_path_buf()],
            max_depth: 6,
            follow_links: false,
        }
    }

    #[test]
    fn finds_trellis_project_and_skips_pruned_dirs() {
        let tmp = tempfile::tempdir().unwrap();
        let proj = tmp.path().join("proj");
        fs::create_dir_all(proj.join(".trellis/tasks/t1")).unwrap();
        fs::write(
            proj.join(".trellis/tasks/t1/task.json"),
            r#"{"id":"t1","title":"T1","status":"in_progress"}"#,
        )
        .unwrap();
        fs::write(
            proj.join(".trellis/tasks/t1/prd.md"),
            "# PRD\n\n## Requirements\n\n- real\n",
        )
        .unwrap();

        let junk = tmp.path().join("node_modules/fake");
        fs::create_dir_all(junk.join(".trellis/tasks/x")).unwrap();

        let result = scan(&opts(tmp.path()));
        assert_eq!(result.projects.len(), 1);
        assert_eq!(result.projects[0].summary.ecosystem, Ecosystem::Trellis);
        assert_eq!(result.projects[0].work_items.len(), 1);
    }

    #[test]
    fn detects_mini_trellis_by_research_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let proj = tmp.path().join("mini");
        fs::create_dir_all(proj.join(".trellis/research")).unwrap();
        fs::write(proj.join(".trellis/research/a.md"), "note").unwrap();

        let result = scan(&opts(tmp.path()));
        assert_eq!(result.projects.len(), 1);
        assert_eq!(result.projects[0].summary.ecosystem, Ecosystem::MiniTrellis);
    }

    #[test]
    fn incremental_scan_discovers_new_project_under_previously_empty_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let area = tmp.path().join("area");
        fs::create_dir_all(&area).unwrap();

        let (first, entries) = scan_with_cache(&opts(tmp.path()), &ScanCache::new());
        assert_eq!(first.projects.len(), 0);
        let mut cache: ScanCache = entries.into_iter().map(|(k, m, e)| (k, (m, e))).collect();

        // Force a stale timestamp for `area` so the walk must descend regardless of
        // filesystem timestamp precision.
        let area_key = lexical_key(&area);
        cache.insert(area_key.clone(), (0, true));

        let proj = area.join("newproj");
        fs::create_dir_all(proj.join(".trellis/tasks/t1")).unwrap();
        fs::write(
            proj.join(".trellis/tasks/t1/task.json"),
            r#"{"id":"t1","title":"T1","status":"in_progress"}"#,
        )
        .unwrap();

        let (second, _) = scan_with_cache(&opts(tmp.path()), &cache);
        assert_eq!(second.projects.len(), 1);
    }

    #[test]
    fn unchanged_empty_dir_is_skipped() {
        let tmp = tempfile::tempdir().unwrap();
        let area = tmp.path().join("area");
        fs::create_dir_all(area.join("sub")).unwrap();

        let (first, entries) = scan_with_cache(&opts(tmp.path()), &ScanCache::new());
        let cache: ScanCache = entries.into_iter().map(|(k, m, e)| (k, (m, e))).collect();
        assert!(first.scanned_dirs >= 3);

        let (second, _) = scan_with_cache(&opts(tmp.path()), &cache);
        assert!(second.scanned_dirs < first.scanned_dirs);
    }
}
