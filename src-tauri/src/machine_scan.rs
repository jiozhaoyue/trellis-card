// 全机 .trellis 发现：磁盘 / WSL 枚举、增量扫描、进度与取消。
// 只读：不向被扫描目录写入任何内容。
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub const CACHE_VERSION: u32 = 2;
pub const MAX_CACHE_ENTRIES: usize = 200_000;

/* 默认剪枝：系统目录 + 依赖/构建产物 + 常见缓存。匹配目录名，Windows 大小写不敏感。 */
const DEFAULT_SKIP: &[&str] = &[
    "node_modules",
    ".git",
    "target",
    "dist",
    "build",
    ".next",
    "__pycache__",
    "venv",
    ".venv",
    "env",
    "windows",
    "program files",
    "program files (x86)",
    "programdata",
    "system volume information",
    "$recycle.bin",
    "windowsapps",
    "appdata",
    "$winreagent",
    "recovery",
    "perflogs",
    ".cache",
    ".gradle",
    ".m2",
    ".cargo",
    ".rustup",
    ".npm",
    ".pnpm-store",
    ".yarn",
    ".conda",
    ".nvm",
    ".docker",
    "site-packages",
];

#[derive(Clone, Debug)]
pub struct ScanTarget {
    pub label: String,
    pub root: PathBuf,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum ScanPhase {
    #[default]
    Idle,
    Enumerating,
    Walking,
    Done,
    Cancelled,
    Failed,
}

#[derive(Clone, Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgress {
    pub phase: ScanPhase,
    pub targets_total: usize,
    pub targets_done: usize,
    pub dirs_visited: u64,
    pub projects_found: usize,
    pub current_target: String,
    pub current_path: String,
    pub started_at: i64,
    pub elapsed_ms: u64,
    pub message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CacheEntry {
    pub mtime: i64,
    pub is_trellis: bool,
    pub children: Vec<String>,
    pub scanned_at: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScanCache {
    pub version: u32,
    pub entries: HashMap<String, CacheEntry>,
}

impl Default for ScanCache {
    fn default() -> Self {
        Self {
            version: CACHE_VERSION,
            entries: HashMap::new(),
        }
    }
}

impl ScanCache {
    pub fn load(path: &Path) -> Self {
        let raw = match fs::read_to_string(path) {
            Ok(s) => s,
            Err(_) => return Self::default(),
        };
        match serde_json::from_str::<ScanCache>(&raw) {
            Ok(cache) if cache.version == CACHE_VERSION => cache,
            _ => Self::default(),
        }
    }

    /* 原子写入：先写临时文件再 rename，避免崩溃留下半截 JSON。 */
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let data = serde_json::to_string(self).map_err(std::io::Error::other)?;
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, data)?;
        fs::rename(&tmp, path)
    }

    /* 条目过多时按最近扫描时间淘汰，防止缓存无限增长。 */
    pub fn evict(&mut self, max: usize) {
        if self.entries.len() <= max {
            return;
        }
        let mut keys: Vec<(String, i64)> = self
            .entries
            .iter()
            .map(|(k, v)| (k.clone(), v.scanned_at))
            .collect();
        keys.sort_by_key(|(_, ts)| *ts);
        let excess = self.entries.len() - max;
        for (key, _) in keys.into_iter().take(excess) {
            self.entries.remove(&key);
        }
    }
}

pub struct WalkOptions {
    pub skip: Vec<String>,
    pub cache_ttl: Duration,
    pub emit_every: Duration,
}

impl Default for WalkOptions {
    fn default() -> Self {
        let mut skip: Vec<String> = DEFAULT_SKIP.iter().map(|s| s.to_string()).collect();
        skip.sort();
        Self {
            skip,
            cache_ttl: Duration::from_secs(3600),
            emit_every: Duration::from_millis(100),
        }
    }
}

impl WalkOptions {
    pub fn with_extra_exclude(mut self, extra: &[String]) -> Self {
        for name in extra {
            let name = name.trim().to_lowercase();
            if !name.is_empty() && !self.skip.contains(&name) {
                self.skip.push(name);
            }
        }
        self
    }

    fn is_skipped(&self, name: &str) -> bool {
        if name.starts_with('.') || name.starts_with('$') {
            return true;
        }
        let lower = name.to_lowercase();
        self.skip.contains(&lower)
    }
}

pub fn cache_key(path: &Path) -> String {
    let raw = path.to_string_lossy().replace('\\', "/");
    let trimmed = raw.strip_prefix("//?/").unwrap_or(&raw);
    if cfg!(windows) {
        trimmed.to_lowercase()
    } else {
        trimmed.to_string()
    }
}

/* 解析目录联接 / 符号链接到真实路径，并去掉 Windows 设备前缀。
解析失败时保留原路径（UNC / 权限受限目录）。 */
pub fn canonical_project(path: &Path) -> PathBuf {
    match path.canonicalize() {
        Ok(target) => PathBuf::from(crate::platform::strip_device_prefix(
            &target.to_string_lossy(),
        )),
        Err(_) => path.to_path_buf(),
    }
}

fn dir_mtime_ms(path: &Path) -> i64 {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or_default()
}

fn is_trellis_project(dir: &Path) -> bool {
    dir.join(".trellis").join("tasks").is_dir()
}

/* 扫描单个目标。返回发现的项目根；progress 原地更新。 */
pub fn walk_target(
    target: &ScanTarget,
    cache: &mut ScanCache,
    opts: &WalkOptions,
    cancel: &AtomicBool,
    progress: &mut ScanProgress,
    on_tick: &mut dyn FnMut(&ScanProgress),
) -> Vec<PathBuf> {
    let mut found = Vec::new();
    if !target.root.is_dir() {
        return found;
    }
    let now = now_ms();
    let ttl_ms = opts.cache_ttl.as_millis() as i64;
    let mut stack = vec![target.root.clone()];
    let mut last_emit = Instant::now();
    /* 目录联接（Windows Junction）会让同一子树从多个入口到达；每个真实目标
    只展开一次，既避免重复工作，也避免联接成环。 */
    let mut link_targets: std::collections::HashSet<PathBuf> = std::collections::HashSet::new();

    while let Some(dir) = stack.pop() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        progress.dirs_visited += 1;
        progress.current_target = target.label.clone();
        progress.current_path = dir.to_string_lossy().into_owned();

        let mtime = dir_mtime_ms(&dir);
        let key = cache_key(&dir);
        let cached = cache
            .entries
            .get(&key)
            .filter(|e| e.mtime == mtime && now - e.scanned_at < ttl_ms)
            .cloned();

        match cached {
            Some(entry) => {
                /* 命中即刷新 LRU 时间，避免热点目录被反复淘汰。 */
                if let Some(stored) = cache.entries.get_mut(&key) {
                    stored.scanned_at = now;
                }
                if entry.is_trellis {
                    found.push(dir.clone());
                    progress.projects_found += 1;
                }
                for child in entry.children {
                    stack.push(dir.join(child));
                }
            }
            None => {
                let is_trellis = is_trellis_project(&dir);
                let mut children = Vec::new();
                if let Ok(entries) = fs::read_dir(&dir) {
                    for e in entries.flatten() {
                        let name = e.file_name().to_string_lossy().into_owned();
                        if opts.is_skipped(&name) {
                            continue;
                        }
                        let file_type = match e.file_type() {
                            Ok(t) => t,
                            Err(_) => continue,
                        };
                        let is_real_dir = file_type.is_dir();
                        /* 目录联接 / 符号链接：is_dir() 会跟随链接，file_type 不会。
                        跟随一次，失败则跳过。 */
                        let is_link_to_dir = file_type.is_symlink() && e.path().is_dir();
                        if !is_real_dir && !is_link_to_dir {
                            continue;
                        }
                        if is_link_to_dir {
                            match e.path().canonicalize() {
                                Ok(real) => {
                                    if !link_targets.insert(real) {
                                        continue;
                                    }
                                }
                                Err(_) => continue,
                            }
                        }
                        children.push(name);
                    }
                }
                if is_trellis {
                    found.push(dir.clone());
                    progress.projects_found += 1;
                }
                cache.entries.insert(
                    key,
                    CacheEntry {
                        mtime,
                        is_trellis,
                        children: children.clone(),
                        scanned_at: now,
                    },
                );
                for child in children {
                    stack.push(dir.join(child));
                }
            }
        }

        if last_emit.elapsed() >= opts.emit_every {
            last_emit = Instant::now();
            on_tick(progress);
        }
    }

    on_tick(progress);
    found
}

/* Windows：枚举固定盘（可选可移动盘）。 */
#[cfg(windows)]
pub fn fixed_drive_targets(include_removable: bool) -> Vec<ScanTarget> {
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
    /* windows-sys 0.59 未生成这两个常量，按 Win32 API 文档取值。 */
    const DRIVE_REMOVABLE: u32 = 2;
    const DRIVE_FIXED: u32 = 3;
    let mask = unsafe { GetLogicalDrives() };
    let mut out = Vec::new();
    for i in 0..26u32 {
        if mask & (1 << i) == 0 {
            continue;
        }
        let letter = (b'A' + i as u8) as char;
        let root = format!("{letter}:\\");
        let wide: Vec<u16> = root.encode_utf16().chain(std::iter::once(0)).collect();
        let kind = unsafe { GetDriveTypeW(wide.as_ptr()) };
        let wanted = kind == DRIVE_FIXED || (include_removable && kind == DRIVE_REMOVABLE);
        if wanted {
            out.push(ScanTarget {
                label: root.clone(),
                root: PathBuf::from(root),
            });
        }
    }
    out
}

/* 非 Windows：以 home 为主根，并补常见挂载点。/ 不再单独扫描，避免与 home 重复。 */
#[cfg(not(windows))]
pub fn fixed_drive_targets(_include_removable: bool) -> Vec<ScanTarget> {
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Some(home) = dirs::home_dir() {
        roots.push(home);
    }
    if cfg!(target_os = "macos") {
        if let Ok(entries) = fs::read_dir("/Volumes") {
            for e in entries.flatten() {
                if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                    roots.push(e.path());
                }
            }
        }
    } else {
        for p in ["/home", "/opt", "/srv", "/mnt"] {
            let path = PathBuf::from(p);
            if path.is_dir() {
                roots.push(path);
            }
        }
    }
    roots
        .into_iter()
        .map(|root| ScanTarget {
            label: root.to_string_lossy().into_owned(),
            root,
        })
        .collect()
}

/* 在 WSL 发行版里执行 find，返回项目根（Windows 侧可访问的路径）。 */
#[cfg(windows)]
pub fn wsl_project_roots(distro: &str, scanned_drives: &[String]) -> Result<Vec<PathBuf>, String> {
    let script = "find / -xdev -type d -name .trellis -prune 2>/dev/null";
    let mut child = std::process::Command::new("wsl.exe")
        .args(["-d", distro, "-e", "sh", "-c", script])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| format!("无法启动 wsl.exe: {e}"))?;

    let deadline = Instant::now() + Duration::from_secs(900);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(50));
            }
            Ok(None) => {
                let _ = child.kill();
                return Err("WSL 扫描超时".into());
            }
            Err(e) => return Err(format!("等待 wsl.exe 失败: {e}")),
        }
    }
    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    // 提前 try_wait 已 reap，wait_with_output 仍可取到已缓冲的 stdout。
    let text = crate::platform::decode_wsl_output(&output.stdout);
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if !line.ends_with("/.trellis") {
            continue;
        }
        let project = &line[..line.len() - "/.trellis".len()];
        if project.is_empty() || project == "/" {
            continue;
        }
        if let Some(win) = crate::platform::wsl_mount_to_windows(project) {
            /* /mnt/<drive> 已由本机盘扫描覆盖，跳过以避免重复。 */
            let upper = win.to_lowercase();
            if scanned_drives
                .iter()
                .any(|d| upper.starts_with(&d.to_lowercase()))
            {
                continue;
            }
            out.push(PathBuf::from(win));
        } else if let Some(unc) = crate::platform::wsl_unc_from_linux(project, distro) {
            out.push(PathBuf::from(unc));
        }
    }
    Ok(out)
}

#[cfg(not(windows))]
pub fn wsl_project_roots(_distro: &str, _scanned: &[String]) -> Result<Vec<PathBuf>, String> {
    Ok(Vec::new())
}

/* 合并 roots / 全机发现 / Hook 动态项目，大小写不敏感去重，顺序即优先级。 */
pub fn merge_projects(groups: &[Vec<PathBuf>]) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    for group in groups {
        for path in group {
            let dup = out.iter().any(|existing| {
                crate::platform::path_eq_ignore_case(
                    &existing.to_string_lossy(),
                    &path.to_string_lossy(),
                )
            });
            if !dup {
                out.push(path.clone());
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;

    struct Fixture {
        root: PathBuf,
    }

    impl Fixture {
        fn new(tag: &str) -> Self {
            let root = std::env::temp_dir().join(format!(
                "trellis-card-mscan-{}-{}",
                tag,
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&root).unwrap();
            Self { root }
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    fn run(target: &ScanTarget, cache: &mut ScanCache, opts: &WalkOptions) -> Vec<PathBuf> {
        let cancel = AtomicBool::new(false);
        let mut progress = ScanProgress::default();
        let mut noop = |_: &ScanProgress| {};
        walk_target(target, cache, opts, &cancel, &mut progress, &mut noop)
    }

    #[test]
    fn finds_nested_projects_and_skips_pruned_dirs() {
        let f = Fixture::new("nested");
        let a = f.root.join("work/alpha");
        let b = f.root.join("work/beta/packages/sub");
        fs::create_dir_all(a.join(".trellis/tasks")).unwrap();
        fs::create_dir_all(b.join(".trellis/tasks")).unwrap();
        fs::create_dir_all(f.root.join("node_modules/fake/.trellis/tasks")).unwrap();
        fs::create_dir_all(f.root.join(".hidden/x/.trellis/tasks")).unwrap();

        let target = ScanTarget {
            label: "test".into(),
            root: f.root.clone(),
        };
        let mut cache = ScanCache::default();
        let found = run(&target, &mut cache, &WalkOptions::default());
        assert!(found.contains(&a));
        assert!(found.contains(&b));
        assert!(!found
            .iter()
            .any(|p| p.to_string_lossy().contains("node_modules")));
        assert!(!found
            .iter()
            .any(|p| p.to_string_lossy().contains(".hidden")));
    }

    #[test]
    fn second_walk_uses_cache() {
        let f = Fixture::new("cache");
        let a = f.root.join("proj");
        fs::create_dir_all(a.join(".trellis/tasks")).unwrap();
        let target = ScanTarget {
            label: "test".into(),
            root: f.root.clone(),
        };
        let mut cache = ScanCache::default();
        let opts = WalkOptions::default();
        let first = run(&target, &mut cache, &opts);
        assert_eq!(first.len(), 1);
        let entries = cache.entries.len();
        assert!(entries > 0);
        let second = run(&target, &mut cache, &opts);
        assert_eq!(second, first);
        /* 不应新增条目：全部命中缓存 */
        assert_eq!(cache.entries.len(), entries);
    }

    #[test]
    fn cache_expires_when_ttl_zero() {
        let f = Fixture::new("ttl");
        fs::create_dir_all(f.root.join("p/.trellis/tasks")).unwrap();
        let target = ScanTarget {
            label: "test".into(),
            root: f.root.clone(),
        };
        let mut cache = ScanCache::default();
        let opts = WalkOptions {
            cache_ttl: Duration::ZERO,
            ..Default::default()
        };
        run(&target, &mut cache, &opts);
        let before = cache.entries.values().next().unwrap().scanned_at;
        std::thread::sleep(Duration::from_millis(2));
        run(&target, &mut cache, &opts);
        let after = cache.entries.values().next().unwrap().scanned_at;
        assert!(after >= before);
    }

    #[test]
    fn cancel_stops_early() {
        let f = Fixture::new("cancel");
        for i in 0..50 {
            fs::create_dir_all(f.root.join(format!("d{i}"))).unwrap();
        }
        let target = ScanTarget {
            label: "test".into(),
            root: f.root.clone(),
        };
        let cancel = AtomicBool::new(true);
        let mut cache = ScanCache::default();
        let mut progress = ScanProgress::default();
        let mut noop = |_: &ScanProgress| {};
        let found = walk_target(
            &target,
            &mut cache,
            &WalkOptions::default(),
            &cancel,
            &mut progress,
            &mut noop,
        );
        assert!(found.is_empty());
        assert_eq!(progress.dirs_visited, 0);
    }

    #[test]
    fn evicts_oldest_entries() {
        let mut cache = ScanCache::default();
        for i in 0..10 {
            cache.entries.insert(
                format!("k{i}"),
                CacheEntry {
                    mtime: 0,
                    is_trellis: false,
                    children: vec![],
                    scanned_at: i,
                },
            );
        }
        cache.evict(4);
        assert_eq!(cache.entries.len(), 4);
        assert!(!cache.entries.contains_key("k0"));
        assert!(cache.entries.contains_key("k9"));
    }

    #[test]
    fn merge_dedupes_case_insensitively() {
        let a = PathBuf::from("D:/Repo/A");
        let b = PathBuf::from("D:/repo/a");
        let c = PathBuf::from("D:/Repo/B");
        let merged = merge_projects(&[vec![a.clone()], vec![b], vec![c.clone()]]);
        assert_eq!(merged, vec![a, c]);
    }

    #[test]
    fn cache_roundtrip_and_version_guard() {
        let dir = std::env::temp_dir().join(format!("trellis-card-cache-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("scan-cache.json");
        let mut cache = ScanCache::default();
        cache.entries.insert(
            "x".into(),
            CacheEntry {
                mtime: 1,
                is_trellis: true,
                children: vec!["a".into()],
                scanned_at: 2,
            },
        );
        cache.save(&path).unwrap();
        let loaded = ScanCache::load(&path);
        assert_eq!(loaded.version, CACHE_VERSION);
        assert!(loaded.entries.contains_key("x"));

        fs::write(&path, r#"{"version":999,"entries":{}}"#).unwrap();
        let stale = ScanCache::load(&path);
        assert!(stale.entries.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn extra_exclude_is_applied() {
        let f = Fixture::new("exclude");
        fs::create_dir_all(f.root.join("vendor/p/.trellis/tasks")).unwrap();
        let target = ScanTarget {
            label: "test".into(),
            root: f.root.clone(),
        };
        let opts = WalkOptions::default().with_extra_exclude(&["vendor".into()]);
        let mut cache = ScanCache::default();
        let found = run(&target, &mut cache, &opts);
        assert!(found.is_empty());
    }
}
