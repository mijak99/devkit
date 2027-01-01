//! Listing the files a workspace is read from, and finding which system owns a path.

use super::{Source, SourceFile, Workspace};
use crate::config::{Config, SystemDecl};
use crate::item::{Kind, Location};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant, UNIX_EPOCH};

/// Backlog.md folders holding one kind of file, relative to the Backlog.md
/// folder.
const BACKLOG_DIRS: &[(&str, Kind, Location)] = &[
    ("tasks", Kind::Ticket, Location::Active),
    ("completed", Kind::Ticket, Location::Completed),
    ("archive/tasks", Kind::Ticket, Location::Archived),
    ("drafts", Kind::Draft, Location::Active),
    ("archive/drafts", Kind::Draft, Location::Archived),
    ("milestones", Kind::Milestone, Location::Active),
    ("archive/milestones", Kind::Milestone, Location::Archived),
];

impl Workspace {
    /// Every file the systems are read from, in reading order: each system's
    /// Backlog.md files, specs, ADRs and design documents, then each system's
    /// test files. A file is listed only for the system owning it.
    pub fn sources(root: &Path, config: &Config) -> Vec<SourceFile> {
        let mut out = Vec::new();
        for sys in &config.systems {
            let l = &sys.locations;
            for (dir, kind, location) in BACKLOG_DIRS {
                let source = Source::Backlog(*kind, *location);
                md_files(root, config, sys, &l.backlog.join(dir), source, &mut out);
            }
            md_files(root, config, sys, &l.specs, Source::Spec, &mut out);
            md_files(root, config, sys, &l.adr, Source::Adr, &mut out);
            md_files(root, config, sys, &l.design, Source::Design, &mut out);
        }
        for sys in &config.systems {
            let base = rel_join(&sys.path, "");
            let mut files: Vec<PathBuf> = sys
                .tests
                .iter()
                .flat_map(|p| glob(root, &base, p))
                .filter(|p| owner(config, p).is_some_and(|s| s.name == sys.name))
                .collect();
            files.sort();
            files.dedup();
            for path in files {
                let (modified, len) = stamp(fs::metadata(root.join(&path)).ok());
                out.push(SourceFile {
                    path,
                    system: sys.name.clone(),
                    source: Source::Test,
                    modified,
                    len,
                });
            }
        }
        out
    }
}

/// The system owning `path` (SYS-002): the one with the deepest configured
/// item location containing it, otherwise the deepest declared path.
pub(super) fn owner<'a>(config: &'a Config, path: &Path) -> Option<&'a SystemDecl> {
    config
        .systems
        .iter()
        .filter_map(|s| {
            s.locations
                .all()
                .iter()
                .filter_map(|(_, l)| depth(l, path))
                .max()
                .map(|d| (d, s))
        })
        .max_by_key(|(d, _)| *d)
        .or_else(|| {
            config
                .systems
                .iter()
                .filter_map(|s| depth(&s.path, path).map(|d| (d, s)))
                .max_by_key(|(d, _)| *d)
        })
        .map(|(_, s)| s)
}

/// The system whose location for `source`'s kind of item is the deepest
/// one containing `path`.
fn owner_by<'a>(config: &'a Config, path: &Path, source: Source) -> Option<&'a SystemDecl> {
    config
        .systems
        .iter()
        .filter_map(|s| {
            let l = &s.locations;
            let loc = match source {
                Source::Backlog(..) => &l.backlog,
                Source::Spec => &l.specs,
                Source::Adr => &l.adr,
                Source::Design | Source::Test => &l.design,
            };
            depth(loc, path).map(|d| (d, s))
        })
        .max_by_key(|(d, _)| *d)
        .map(|(_, s)| s)
}

/// How many components `dir` has, if it contains `path`.
fn depth(dir: &Path, path: &Path) -> Option<usize> {
    if dir == Path::new(".") {
        Some(0)
    } else {
        path.starts_with(dir).then(|| dir.components().count())
    }
}

impl Workspace {
    /// WEB-005, TUI-007: a hash over `devkit.toml`, each system's settings
    /// and every source file's path, modification time and size: the listing
    /// the index uses, read without opening the item files. It differs
    /// whenever the repository's files do.
    pub fn change_stamp(root: &Path) -> String {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut h = DefaultHasher::new();
        if let Ok((config, text)) = Workspace::read_config(root) {
            text.hash(&mut h);
            // Settings live outside the item files.
            for s in &config.systems {
                let yml = root.join(&s.locations.backlog).join("config.yml");
                fs::read_to_string(yml).unwrap_or_default().hash(&mut h);
            }
            for s in Workspace::sources(root, &config) {
                (&s.path, s.modified, s.len).hash(&mut h);
            }
            // planned releases (ADR 0026) and composite ones (REL-006) are
            // read outside the item files
            for dir in config.systems.iter().flat_map(|s| {
                [
                    s.locations.backlog.join("releases"),
                    s.path.join("releases"),
                ]
            }) {
                for e in entries(&root.join(&dir)) {
                    let (modified, len) = stamp(e.metadata().ok());
                    (dir.join(e.file_name()), modified, len).hash(&mut h);
                }
            }
        }
        format!("{:016x}", h.finish())
    }
}

/// Modification time (ns since the epoch) and length from `meta`.
pub(crate) fn stamp(meta: Option<fs::Metadata>) -> (i64, u64) {
    meta.map_or((0, 0), |m| {
        let t = m
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_nanos() as i64);
        (t, m.len())
    })
}

/// The entries of `dir`; none if it cannot be read.
fn entries(dir: &Path) -> impl Iterator<Item = fs::DirEntry> {
    fs::read_dir(dir).into_iter().flatten().flatten()
}

/// `.md` files in `dir` (relative to the root) for `sys`, sorted, excluding
/// Backlog.md's `readme.md` files. Only design folders are walked into. A
/// file is kept if `sys` owns that kind of item there (SYS-002).
fn md_files(
    root: &Path,
    config: &Config,
    sys: &SystemDecl,
    dir: &Path,
    source: Source,
    out: &mut Vec<SourceFile>,
) {
    let recursive = source == Source::Design;
    fn walk(abs: &Path, rel: &Path, recursive: bool, out: &mut Vec<(PathBuf, i64, u64)>) {
        for e in entries(abs) {
            let name = e.file_name();
            let r = rel.join(&name);
            // The directory entry carries type and metadata, so no file is
            // opened or stat'ed here.
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                if recursive {
                    walk(&abs.join(&name), &r, recursive, out);
                }
            } else if r.extension().is_some_and(|x| x == "md")
                && !name.eq_ignore_ascii_case("readme.md")
            {
                let (m, l) = stamp(e.metadata().ok());
                out.push((r, m, l));
            }
        }
    }
    let mut found = Vec::new();
    walk(&root.join(dir), dir, recursive, &mut found);
    found.retain(|(p, ..)| owner_by(config, p, source).is_some_and(|s| s.name == sys.name));
    found.sort();
    out.extend(found.into_iter().map(|(path, modified, len)| SourceFile {
        path,
        system: sys.name.clone(),
        source,
        modified,
        len,
    }));
}

fn rel_join(base: &Path, dir: &str) -> PathBuf {
    if base == Path::new(".") {
        PathBuf::from(dir)
    } else {
        base.join(dir)
    }
}

/// Files under `root/base` matched by `pattern`: `/`-separated, `*` within a
/// segment, `**` across segments; a matched folder gives every file below
/// it. Paths are relative to `root`.
fn glob(root: &Path, base: &Path, pattern: &str) -> Vec<PathBuf> {
    let ttl = Duration::from_millis(WALK_TTL_MS.load(Ordering::Relaxed));
    if ttl.is_zero() {
        return walk(root, base, pattern);
    }
    let key = (root.to_path_buf(), base.to_path_buf(), pattern.to_string());
    if let Some((at, found)) = WALKS.lock().unwrap().get(&key)
        && at.elapsed() < ttl
    {
        return found.clone();
    }
    let found = walk(root, base, pattern);
    WALKS
        .lock()
        .unwrap()
        .insert(key, (Instant::now(), found.clone()));
    found
}

static WALK_TTL_MS: AtomicU64 = AtomicU64::new(0);
type Walks = Mutex<HashMap<(PathBuf, PathBuf, String), (Instant, Vec<PathBuf>)>>;
static WALKS: LazyLock<Walks> = LazyLock::new(Mutex::default);

/// A long-running process (`devkit serve`) calls this so that every read
/// within `ttl` of a walk reuses its result. A `**` pattern visits every
/// folder under its base, `node_modules` included, and that walk costs far
/// more than reading the tickets; the files found are still stat'ed on each
/// read, so only a file added or removed shows up up to `ttl` late.
// ponytail: fixed TTL; check directory modification times instead if a late listing ever matters.
pub fn remember_walks(ttl: Duration) {
    WALK_TTL_MS.store(ttl.as_millis() as u64, Ordering::Relaxed);
}

// A fixed list, not .gitignore: no `ignore` dependency (ADR 0024).
/// Folders a `**` never descends into: they hold no tests and can hold thousands of files.
const SKIPPED_BY_GLOB: [&str; 4] = [".git", ".devkit", "node_modules", "target"];

fn walk(root: &Path, base: &Path, pattern: &str) -> Vec<PathBuf> {
    fn dirs_below(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
        out.push(dir.to_path_buf());
        for e in entries(&root.join(dir)) {
            if e.file_type().is_ok_and(|t| t.is_dir())
                && !SKIPPED_BY_GLOB.iter().any(|s| e.file_name() == *s)
            {
                dirs_below(root, &dir.join(e.file_name()), out);
            }
        }
    }
    fn files_below(root: &Path, p: &Path, out: &mut Vec<PathBuf>) {
        let abs = root.join(p);
        if abs.is_file() {
            out.push(p.to_path_buf());
        } else {
            for e in entries(&abs) {
                files_below(root, &p.join(e.file_name()), out);
            }
        }
    }
    let mut current = vec![base.to_path_buf()];
    for seg in pattern.split('/').filter(|s| !s.is_empty() && *s != ".") {
        let mut next = Vec::new();
        for dir in &current {
            if seg == "**" {
                dirs_below(root, dir, &mut next);
                continue;
            }
            for e in entries(&root.join(dir)) {
                let name = e.file_name();
                if wildcard(seg.as_bytes(), name.to_string_lossy().as_bytes()) {
                    next.push(dir.join(name));
                }
            }
        }
        current = next;
    }
    let mut out = Vec::new();
    for p in current {
        files_below(root, &p, &mut out);
    }
    out
}

/// `*` matches any run of characters; everything else matches itself.
fn wildcard(p: &[u8], s: &[u8]) -> bool {
    match p.split_first() {
        None => s.is_empty(),
        Some((b'*', rest)) => (0..=s.len()).any(|i| wildcard(rest, &s[i..])),
        Some((c, rest)) => s.first() == Some(c) && wildcard(rest, &s[1..]),
    }
}
