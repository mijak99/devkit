//! A repository opened through its `devkit.toml`: systems, their items,
//! relations, and reference resolution.
//!
//! Opening runs in three steps so that an index can cache the middle one:
//! `sources` lists the files to read (no file is opened), `parse` turns one
//! file into a `FileRecord` that depends on no other file, and `assemble`
//! joins the records and resolves references between them.

use crate::config::{self, Config, ConfigError, SystemDecl};
use crate::item::{Item, Kind, Location, Problem, ReqStatus, TicketFields};
use crate::relations::{End, Link, Relation, header_lines, header_relation, parse_entry};
use crate::{BacklogConfig, Checklist, Frontmatter, Section, TicketDoc};
use crate::{commits, git};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant, UNIX_EPOCH};

#[derive(Debug, thiserror::Error)]
pub enum OpenError {
    #[error("no devkit.toml in {0}")]
    NotFound(PathBuf),
    #[error("cannot read {path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error(transparent)]
    Config(#[from] ConfigError),
}

#[derive(Debug)]
pub struct Workspace {
    pub root: PathBuf,
    pub config: Config,
    pub items: Vec<Item>,
    pub relations: Vec<Relation>,
    pub problems: Vec<Problem>,
    /// (system, lower-case ID) to item indices.
    by_id: HashMap<(String, String), Vec<usize>>,
    /// Per item, indices into `relations` where it is the source / target.
    outgoing: Vec<Vec<usize>>,
    incoming: Vec<Vec<usize>>,
}

/// The outcome of resolving a reference such as `TASK-12` or `worker:API-003`.
#[derive(Debug, PartialEq, Eq)]
pub enum Resolution<'a> {
    Found(&'a Item),
    NotFound,
    UnknownSystem(String),
    Ambiguous(Vec<&'a Item>),
}

/// How a file is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Backlog(Kind, Location),
    Spec,
    Adr,
    Design,
    Test,
}

/// A file to read, with what an index needs to tell whether it changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    /// Relative to the root.
    pub path: PathBuf,
    pub system: String,
    pub source: Source,
    /// Modification time in nanoseconds since the Unix epoch, 0 if unknown.
    pub modified: i64,
    pub len: u64,
}

/// What one file contributes. It depends on no other file, so an index can
/// keep it until the file changes.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileRecord {
    items: Vec<Item>,
    problems: Vec<Problem>,
    /// Relations declared by this file's items; `item` indexes `items`.
    decls: Vec<Decl>,
    /// Requirement-like tokens in a test file, with the line of their first
    /// mention.
    mentions: Vec<(String, usize)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Decl {
    item: usize,
    /// A type's name or reverse name, as written.
    name: String,
    reference: String,
    line: usize,
}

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
    /// The nearest directory at or above `start` holding a `devkit.toml`.
    pub fn find_root(start: &Path) -> Option<PathBuf> {
        start
            .ancestors()
            .find(|d| d.join(config::FILE_NAME).is_file())
            .map(Path::to_path_buf)
    }

    /// Reads `devkit.toml` in `root` and every system's items.
    pub fn open(root: &Path) -> Result<Workspace, OpenError> {
        let (config, _) = Self::read_config(root)?;
        let records = Self::sources(root, &config)
            .iter()
            .map(|s| Self::parse(root, &config, s))
            .collect();
        Ok(Self::assemble(root.to_path_buf(), config, records))
    }

    /// The parsed `devkit.toml` of `root`, and its text.
    pub fn read_config(root: &Path) -> Result<(Config, String), OpenError> {
        let path = root.join(config::FILE_NAME);
        if !path.is_file() {
            return Err(OpenError::NotFound(root.to_path_buf()));
        }
        let text = fs::read_to_string(&path).map_err(|source| OpenError::Io { path, source })?;
        Ok((Config::parse(&text)?, text))
    }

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

    /// Reads and parses one file.
    pub fn parse(root: &Path, config: &Config, file: &SourceFile) -> FileRecord {
        let mut rec = FileRecord::default();
        let text = match fs::read_to_string(root.join(&file.path)) {
            Ok(t) => t,
            // Binary and non-UTF-8 test files hold no references.
            Err(_) if file.source == Source::Test => String::new(),
            Err(e) => {
                rec.problem(&file.path, 1, format!("cannot read: {e}"));
                return rec;
            }
        };
        let sys = config
            .systems
            .iter()
            .find(|s| s.name == file.system)
            .expect("sources name declared systems");
        let path = file.path.clone();
        match file.source {
            Source::Backlog(kind, location) => {
                rec.backlog(config, sys, path, &text, kind, location)
            }
            Source::Spec => rec.spec(config, sys, path, &text),
            Source::Adr => rec.adr(config, sys, path, &text),
            Source::Design => rec.design(config, sys, path, &text),
            Source::Test => rec.test(sys, path, &text),
        }
        rec
    }

    /// Joins `records` and resolves the relations they declare.
    pub fn assemble(root: PathBuf, config: Config, records: Vec<FileRecord>) -> Workspace {
        let mut ws = Workspace {
            root,
            config,
            items: Vec::new(),
            relations: Vec::new(),
            problems: Vec::new(),
            by_id: HashMap::new(),
            outgoing: Vec::new(),
            incoming: Vec::new(),
        };
        let mut decls = Vec::new();
        let mut mentions = Vec::new();
        for r in records {
            let base = ws.items.len();
            ws.items.extend(r.items);
            ws.problems.extend(r.problems);
            decls.extend(r.decls.into_iter().map(|d| Decl {
                item: d.item + base,
                ..d
            }));
            mentions.extend(r.mentions.into_iter().map(|(t, line)| (base, t, line)));
        }
        for (n, i) in ws.items.iter().enumerate() {
            ws.by_id
                .entry((i.system.clone(), i.id.to_lowercase()))
                .or_default()
                .push(n);
        }
        ws.link(decls);
        ws.verify(mentions);
        ws.index_relations();
        ws
    }

    /// Adds the git history: each non-merge commit as an item, an
    /// `implements` relation to each item its message references (GIT-001,
    /// GIT-004), and a `changes` relation from each ticket it names to each
    /// requirement, ADR and design document whose text it changes
    /// (GIT-005). Outside a git repository nothing is added.
    // ponytail: reads all history on each call; cache commit records in the index (keyed by hash) when histories grow large.
    pub fn add_history(&mut self) -> Result<(), String> {
        if !git::is_repository(&self.root) {
            return Ok(());
        }
        let base = self.items.len();
        let mut items = Vec::new();
        let mut relations = Vec::new();
        let mut changes: BTreeSet<(usize, usize)> = BTreeSet::new();
        for (n, c) in git::history(&self.root)?.iter().enumerate() {
            let me = base + n;
            let short = c.hash[..c.hash.len().min(7)].to_string();
            let at = PathBuf::from(format!("commit {short}"));
            let refs = commits::references(self, &c.message, &c.files);
            for r in &refs {
                let ends: Vec<End> = if r.targets.is_empty() {
                    vec![End::Missing(r.text.clone())]
                } else {
                    r.targets.iter().map(|t| End::Item(*t)).collect()
                };
                relations.extend(ends.into_iter().map(|to| Relation {
                    name: "implements".into(),
                    from: End::Item(me),
                    to,
                    path: at.clone(),
                    line: 0,
                }));
            }
            let tickets: BTreeSet<usize> = refs
                .iter()
                .filter(|r| r.key == "Task" || r.key.is_empty())
                .flat_map(|r| r.targets.iter().copied())
                .filter(|t| self.items[*t].kind == Kind::Ticket)
                .collect();
            if !tickets.is_empty() {
                let docs = self.changed_documents(&c.hash, &c.files);
                for t in &tickets {
                    // One relation per ticket and document, from the first commit.
                    for d in docs.iter().filter(|d| changes.insert((*t, **d))) {
                        relations.push(Relation {
                            name: "changes".into(),
                            from: End::Item(*t),
                            to: End::Item(*d),
                            path: at.clone(),
                            line: 0,
                        });
                    }
                }
            }
            let owners: BTreeSet<&str> = c
                .files
                .iter()
                .filter_map(|f| owner(&self.config, Path::new(f)).map(|s| s.name.as_str()))
                .collect();
            items.push(Item {
                system: if owners.len() == 1 {
                    owners.first().unwrap().to_string()
                } else {
                    String::new()
                },
                kind: Kind::Commit,
                id: short,
                title: c.message.lines().next().unwrap_or("").to_string(),
                path: PathBuf::new(),
                line: 0,
                location: Location::Active,
                req_status: None,
                ticket: None,
            });
        }
        self.items.extend(items);
        self.relations.extend(relations);
        self.index_relations();
        Ok(())
    }

    /// The requirements, ADRs and design documents whose text commit `hash`
    /// changed: a whole ADR or design document, and in a spec file each
    /// requirement whose section, in the file as committed, holds a changed
    /// line. Items are matched by their current path and ID.
    pub(crate) fn changed_documents(&self, hash: &str, files: &[String]) -> BTreeSet<usize> {
        let mut out = BTreeSet::new();
        for f in files {
            let path = Path::new(f);
            let here: Vec<usize> = (0..self.items.len())
                .filter(|&n| self.items[n].path == path)
                .collect();
            if here
                .iter()
                .any(|&n| matches!(self.items[n].kind, Kind::Adr | Kind::Design))
            {
                out.extend(here);
                continue;
            }
            if !here
                .iter()
                .any(|&n| self.items[n].kind == Kind::Requirement)
            {
                continue;
            }
            let (Ok(ranges), Ok(text)) = (
                git::changed_lines(&self.root, hash, f),
                git::show(&self.root, hash, f),
            ) else {
                continue;
            };
            let headings: Vec<(usize, &str)> = text
                .lines()
                .enumerate()
                .filter_map(|(i, l)| requirement_heading(l).map(|(id, _)| (i + 1, id)))
                .collect();
            for (start, count) in ranges {
                for line in start..start + count.max(1) {
                    if let Some((_, id)) = headings.iter().rev().find(|(h, _)| *h <= line) {
                        out.extend(here.iter().copied().filter(|&n| self.items[n].id == *id));
                    }
                }
            }
        }
        out
    }

    fn index_relations(&mut self) {
        self.outgoing = vec![Vec::new(); self.items.len()];
        self.incoming = vec![Vec::new(); self.items.len()];
        for (n, r) in self.relations.iter().enumerate() {
            if let End::Item(i) = r.from {
                self.outgoing[i].push(n);
            }
            if let End::Item(i) = r.to {
                self.incoming[i].push(n);
            }
        }
    }

    /// Every relation of item `item` (an index into `items`), named as
    /// seen from it (LINK-006): outgoing ones first.
    pub fn links(&self, item: usize) -> Vec<Link<'_>> {
        let named = |n: &usize, out: bool| {
            let r = &self.relations[*n];
            let (t, _) = self.config.relation(&r.name)?;
            Some(if out {
                Link {
                    name: &t.name,
                    other: &r.to,
                    relation: r,
                }
            } else {
                Link {
                    name: &t.reverse,
                    other: &r.from,
                    relation: r,
                }
            })
        };
        let out = self
            .outgoing
            .get(item)
            .into_iter()
            .flatten()
            .filter_map(|n| named(n, true));
        // A relation from an item to itself is listed once, as outgoing.
        let inc = self
            .incoming
            .get(item)
            .into_iter()
            .flatten()
            .filter(|n| self.relations[**n].from != End::Item(item))
            .filter_map(|n| named(n, false));
        out.chain(inc).collect()
    }

    pub fn system(&self, name: &str) -> Option<&SystemDecl> {
        self.config.systems.iter().find(|s| s.name == name)
    }

    /// The system owning `path` (relative to the root): the deepest declared
    /// path containing it.
    pub fn system_of(&self, path: &Path) -> Option<&SystemDecl> {
        owner(&self.config, path)
    }

    pub fn items_of<'a>(&'a self, system: &'a str) -> impl Iterator<Item = &'a Item> + 'a {
        self.items.iter().filter(move |i| i.system == system)
    }

    /// Resolves `reference` as written in an item of `from_system`: `ID`
    /// within that system, `system:ID` in the named one. Ticket, draft and
    /// milestone IDs match regardless of case.
    pub fn resolve(&self, from_system: &str, reference: &str) -> Resolution<'_> {
        match self.indices(from_system, reference) {
            Err(system) => Resolution::UnknownSystem(system),
            Ok(found) => match found.as_slice() {
                [] => Resolution::NotFound,
                [i] => Resolution::Found(&self.items[*i]),
                _ => Resolution::Ambiguous(found.iter().map(|i| &self.items[*i]).collect()),
            },
        }
    }

    /// As `resolve`, giving indices into `items`; `Err` names an unknown
    /// system.
    pub fn indices(&self, from_system: &str, reference: &str) -> Result<Vec<usize>, String> {
        let (system, id) = match reference.split_once(':') {
            Some((s, id)) => (s.trim(), id.trim()),
            None => (from_system, reference.trim()),
        };
        if self.system(system).is_none() {
            return Err(system.to_string());
        }
        let found = self
            .by_id
            .get(&(system.to_string(), id.to_lowercase()))
            .map_or(&[][..], Vec::as_slice);
        Ok(found
            .iter()
            .copied()
            .filter(|&n| {
                let i = &self.items[n];
                match i.kind {
                    Kind::Ticket | Kind::Draft | Kind::Milestone => true,
                    Kind::Requirement | Kind::Adr => i.id == id,
                    Kind::Design | Kind::Test | Kind::Commit => false,
                }
            })
            .collect())
    }

    /// Where new tickets of `sys` are written, relative to the root.
    pub fn tickets_dir(&self, sys: &SystemDecl) -> PathBuf {
        sys.locations.backlog.join("tasks")
    }

    pub fn backlog_config(&self, sys: &SystemDecl) -> crate::Result<BacklogConfig> {
        BacklogConfig::read(&self.root.join(&sys.locations.backlog).join("config.yml"))
    }

    /// The highest `PREFIX-n` ticket number in `system`, completed and
    /// archived tickets included, plus one (IDS-001, IDS-002).
    pub fn next_ticket_id(&self, system: &str, prefix: &str) -> String {
        let prefix = format!("{}-", prefix.to_uppercase());
        let max = self
            .items_of(system)
            .filter(|i| i.kind == Kind::Ticket)
            .filter_map(|i| {
                i.id.to_uppercase()
                    .strip_prefix(&prefix)?
                    .parse::<u64>()
                    .ok()
            })
            .max()
            .unwrap_or(0);
        format!("{prefix}{}", max + 1)
    }

    /// Writes `text` to `path` (relative to the root) through a temporary
    /// file renamed into place. `expected` is the content read before the
    /// edit; if the file now differs, nothing is written. `None` creates the
    /// file and refuses to replace an existing one.
    pub fn write(&self, path: &Path, expected: Option<&str>, text: &str) -> crate::Result<()> {
        self.writable()?;
        let abs = self.root.join(path);
        let io = |source| crate::Error::Io {
            path: path.to_path_buf(),
            source,
        };
        match expected {
            Some(old) => {
                if fs::read_to_string(&abs).map_err(io)? != old {
                    return Err(crate::Error::Changed(path.to_path_buf()));
                }
            }
            None if abs.exists() => return Err(crate::Error::Exists(path.to_path_buf())),
            None => {
                if let Some(dir) = abs.parent() {
                    fs::create_dir_all(dir).map_err(io)?;
                }
            }
        }
        let name = abs.file_name().unwrap_or_default().to_string_lossy();
        let tmp = abs.with_file_name(format!(".{name}.devkit-tmp"));
        fs::write(&tmp, text).map_err(io)?;
        fs::rename(&tmp, &abs).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            io(e)
        })
    }

    /// Applies `changes` as one operation: either every file ends up as
    /// asked, or every file is left as it was. Each change's `expected` is
    /// the content read before planning (`None`: the file must not exist).
    pub fn write_all(&self, changes: &[Change]) -> crate::Result<()> {
        self.writable()?;
        self.write_all_failing_at(changes, None)
    }

    /// Refuses writes to a repository of a newer schema than this binary
    /// knows (MIGR-002); reading it still works.
    pub fn writable(&self) -> crate::Result<()> {
        if self.config.schema > crate::migrate::SCHEMA {
            return Err(crate::Error::NewerSchema(self.config.schema));
        }
        Ok(())
    }

    /// `write_all` without the schema check, failing just before change
    /// `fail_at` is swapped in; for migrations and tests of the undo path.
    #[doc(hidden)]
    pub fn write_all_failing_at(
        &self,
        changes: &[Change],
        fail_at: Option<usize>,
    ) -> crate::Result<()> {
        let abs = |p: &Path| self.root.join(p);
        let io = |p: &Path, source| crate::Error::Io {
            path: p.to_path_buf(),
            source,
        };
        for c in changes {
            match (&c.expected, fs::read_to_string(abs(&c.path))) {
                (Some(old), Ok(now)) if *old == now => {}
                (None, Err(e)) if e.kind() == std::io::ErrorKind::NotFound => {}
                (None, _) => return Err(crate::Error::Exists(c.path.clone())),
                _ => return Err(crate::Error::Changed(c.path.clone())),
            }
        }
        let tmp = |p: &Path| sibling(&abs(p), "devkit-tmp");
        let bak = |p: &Path| sibling(&abs(p), "devkit-bak");
        let remove_temps = || {
            for c in changes.iter().filter(|c| c.text.is_some()) {
                let _ = fs::remove_file(tmp(&c.path));
            }
        };
        for c in changes {
            if let Some(text) = &c.text {
                let staged = abs(&c.path)
                    .parent()
                    .map_or(Ok(()), fs::create_dir_all)
                    .and_then(|_| fs::write(tmp(&c.path), text));
                if let Err(e) = staged {
                    remove_temps();
                    return Err(io(&c.path, e));
                }
            }
        }
        // Per change: 1 once the original is moved aside, 2 once the new
        // text is in place.
        let mut stage = vec![0u8; changes.len()];
        let mut failed = None;
        for (n, c) in changes.iter().enumerate() {
            let mut step = || -> std::io::Result<()> {
                if fail_at == Some(n) {
                    return Err(std::io::Error::other("injected failure"));
                }
                if c.expected.is_some() {
                    fs::rename(abs(&c.path), bak(&c.path))?;
                    stage[n] = 1;
                }
                if c.text.is_some() {
                    fs::rename(tmp(&c.path), abs(&c.path))?;
                    stage[n] = 2;
                }
                Ok(())
            };
            if let Err(e) = step() {
                failed = Some(io(&c.path, e));
                break;
            }
        }
        if let Some(e) = failed {
            for (n, c) in changes.iter().enumerate().rev() {
                if stage[n] == 2 && c.text.is_some() {
                    let _ = fs::remove_file(abs(&c.path));
                }
                if stage[n] >= 1 && c.expected.is_some() {
                    let _ = fs::rename(bak(&c.path), abs(&c.path));
                }
            }
            remove_temps();
            return Err(e);
        }
        for c in changes.iter().filter(|c| c.expected.is_some()) {
            let _ = fs::remove_file(bak(&c.path));
        }
        Ok(())
    }

    /// Resolves the declared relations. A reference to no item is kept as
    /// `End::Missing`; `check` reports it.
    fn link(&mut self, decls: Vec<Decl>) {
        let mut out = Vec::new();
        for d in decls {
            let Some((t, forward)) = self.config.relation(&d.name) else {
                continue;
            };
            let me = &self.items[d.item];
            for target in self.targets(&me.system, &d.reference) {
                let (from, to) = if forward {
                    (End::Item(d.item), target)
                } else {
                    (target, End::Item(d.item))
                };
                out.push(Relation {
                    name: t.name.clone(),
                    from,
                    to,
                    path: me.path.clone(),
                    line: d.line,
                });
            }
        }
        self.relations.extend(out);
    }

    /// A `verifies` relation from a test file to each requirement it names
    /// (LINK-005), at the line of the first mention.
    fn verify(&mut self, mentions: Vec<(usize, String, usize)>) {
        let mut seen: Vec<(usize, usize)> = Vec::new();
        for (test, token, line) in mentions {
            let system = self.items[test].system.clone();
            for target in self.indices(&system, &token).unwrap_or_default() {
                if self.items[target].kind == Kind::Requirement && !seen.contains(&(test, target)) {
                    seen.push((test, target));
                    self.relations.push(Relation {
                        name: "verifies".into(),
                        from: End::Item(test),
                        to: End::Item(target),
                        path: self.items[test].path.clone(),
                        line,
                    });
                }
            }
        }
    }

    /// The items `reference` names from `system`; a capability code such as
    /// `STORE` or `worker:API` names every requirement of that capability.
    fn targets(&self, system: &str, reference: &str) -> Vec<End> {
        if let Ok(found) = self.indices(system, reference) {
            if !found.is_empty() {
                return found.into_iter().map(End::Item).collect();
            }
            let (sys, code) = reference.split_once(':').unwrap_or((system, reference));
            let code = code.trim();
            if !code.is_empty() && code.chars().all(|c| c.is_ascii_uppercase()) {
                let prefix = format!("{code}-");
                let reqs: Vec<End> = (0..self.items.len())
                    .filter(|&n| {
                        let i = &self.items[n];
                        i.kind == Kind::Requirement
                            && i.system == sys.trim()
                            && i.id.starts_with(&prefix)
                    })
                    .map(End::Item)
                    .collect();
                if !reqs.is_empty() {
                    return reqs;
                }
            }
        }
        vec![End::Missing(reference.to_string())]
    }
}

impl FileRecord {
    fn problem(&mut self, path: &Path, line: usize, message: String) {
        self.problems.push(Problem {
            path: path.to_path_buf(),
            line,
            message,
        });
    }

    fn push(&mut self, item: Item) -> usize {
        self.items.push(item);
        self.items.len() - 1
    }

    fn declare(&mut self, item: usize, name: &str, reference: &str, line: usize) {
        self.decls.push(Decl {
            item,
            name: name.to_string(),
            reference: reference.trim().to_string(),
            line,
        });
    }

    /// The `Key: value` lines under line `heading` of `lines` that name a
    /// relation type (LINK-004); other keys (`Status:`, `Date:`) are not
    /// relations.
    fn declare_header(&mut self, config: &Config, item: usize, lines: &[&str], heading: usize) {
        for (line, key, value) in header_lines(lines, heading) {
            let name = header_relation(key);
            if config.relation(&name).is_none() {
                continue;
            }
            for r in value.split(',').filter(|r| !r.trim().is_empty()) {
                self.declare(item, &name, r, line);
            }
        }
    }

    fn backlog(
        &mut self,
        config: &Config,
        sys: &SystemDecl,
        path: PathBuf,
        src: &str,
        kind: Kind,
        location: Location,
    ) {
        let doc = TicketDoc::parse(src);
        let (id, title) = match (doc.id(), doc.title()) {
            (Ok(Some(id)), Ok(title)) => (id, title.unwrap_or_default()),
            (Ok(None), _) => return self.problem(&path, 1, "no `id` in frontmatter".into()),
            (Err(e), _) | (_, Err(e)) => return self.problem(&path, 1, e.to_string()),
        };
        let fm = doc.frontmatter().expect("an id implies frontmatter");
        let s = |k: &str| fm.get_str(k).ok().flatten();
        let l = |k: &str| fm.get_list(k).unwrap_or_default();
        let ac = doc.body().checklist(Checklist::AcceptanceCriteria);
        let fields = TicketFields {
            status: s("status"),
            priority: s("priority"),
            milestone: s("milestone"),
            created_date: s("created_date"),
            updated_date: s("updated_date"),
            labels: l("labels"),
            assignee: l("assignee"),
            dependencies: l("dependencies"),
            ac_done: ac.iter().filter(|i| i.checked).count(),
            ac_total: ac.len(),
            final_summary: doc
                .body()
                .section(Section::FinalSummary)
                .is_some_and(|s| !s.is_empty()),
            renumbered_from: doc
                .body()
                .section(Section::Notes)
                .unwrap_or_default()
                .lines()
                .filter_map(|l| l.trim().strip_prefix("Renumbered:")?.split_once("->"))
                .map(|(old, _)| old.trim().to_string())
                .collect(),
            ordinal: s("ordinal").and_then(|o| o.parse().ok()),
        };
        let me = self.push(Item {
            system: sys.name.clone(),
            kind,
            id,
            title,
            path: path.clone(),
            line: 1,
            location,
            req_status: None,
            ticket: Some(fields),
        });
        self.declare_ticket(config, me, &path, fm);
    }

    /// Backlog.md's `dependencies` and `parent_task_id`, and devkit's
    /// `relations:` list (LINK-003).
    fn declare_ticket(&mut self, config: &Config, item: usize, path: &Path, fm: &Frontmatter) {
        let read = (
            fm.get_list("dependencies"),
            fm.get_str("parent_task_id"),
            fm.get_list("relations"),
        );
        let (deps, parent, entries) = match read {
            (Ok(d), Ok(p), Ok(r)) => (d, p, r),
            (Err(e), ..) | (_, Err(e), _) | (.., Err(e)) => {
                return self.problem(path, 1, e.to_string());
            }
        };
        for d in deps {
            self.declare(item, "blocked by", &d, 1);
        }
        if let Some(p) = parent.filter(|p| !p.trim().is_empty()) {
            self.declare(item, "child", &p, 1);
        }
        for e in entries {
            match parse_entry(&e) {
                Some((name, r)) if config.relation(name).is_some() => {
                    self.declare(item, name, r, 1)
                }
                _ => self.problem(
                    path,
                    1,
                    format!("relations: `{e}` is not `<type> <ref>` with a known type"),
                ),
            }
        }
    }

    fn spec(&mut self, config: &Config, sys: &SystemDecl, path: PathBuf, src: &str) {
        let (fm, _) = Frontmatter::split(src);
        let code = match fm.map(|f| f.get_str("code")) {
            Some(Ok(Some(c))) => c,
            Some(Err(e)) => return self.problem(&path, 1, e.to_string()),
            _ => return self.problem(&path, 1, "spec has no `code` in frontmatter".into()),
        };
        let lines: Vec<&str> = src.lines().collect();
        let mut fence = false;
        for (i, line) in lines.iter().enumerate() {
            let t = line.trim_start();
            if t.starts_with("```") || t.starts_with("~~~") {
                fence = !fence;
            }
            if fence {
                continue;
            }
            let Some((id, title)) = requirement_heading(line) else {
                continue;
            };
            if !id.starts_with(&format!("{code}-")) {
                self.problem(
                    &path,
                    i + 1,
                    format!("requirement {id} does not use the file's code {code}"),
                );
                continue;
            }
            let status = lines[i + 1..]
                .iter()
                .find(|l| !l.trim().is_empty())
                .and_then(|l| l.trim().strip_prefix("Status:"))
                .map_or(ReqStatus::Missing, |s| match s.trim() {
                    "approved" => ReqStatus::Approved,
                    "future" => ReqStatus::Future,
                    other => ReqStatus::Other(other.to_string()),
                });
            let me = self.push(Item {
                system: sys.name.clone(),
                kind: Kind::Requirement,
                id: id.to_string(),
                title: title.to_string(),
                path: path.clone(),
                line: i + 1,
                location: Location::Active,
                req_status: Some(status),
                ticket: None,
            });
            self.declare_header(config, me, &lines, i);
        }
    }

    fn adr(&mut self, config: &Config, sys: &SystemDecl, path: PathBuf, src: &str) {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        let digits: String = name.chars().take_while(char::is_ascii_digit).collect();
        if digits.len() != 4 || name.as_bytes().get(4) != Some(&b'-') {
            return self.problem(
                &path,
                1,
                "ADR file name must start with a 4-digit number and `-`".into(),
            );
        }
        let title = first_heading(src)
            .map(|h| {
                h.trim_start_matches(&digits)
                    .trim_start_matches('.')
                    .trim()
                    .to_string()
            })
            .unwrap_or_default();
        let me = self.push(Item {
            system: sys.name.clone(),
            kind: Kind::Adr,
            id: digits,
            title,
            path,
            line: 1,
            location: Location::Active,
            req_status: None,
            ticket: None,
        });
        self.declare_doc_header(config, me, src);
    }

    fn design(&mut self, config: &Config, sys: &SystemDecl, path: PathBuf, src: &str) {
        let id = path
            .strip_prefix(&sys.locations.design)
            .unwrap_or(&path)
            .with_extension("")
            .to_string_lossy()
            .replace('\\', "/");
        let me = self.push(Item {
            system: sys.name.clone(),
            kind: Kind::Design,
            id,
            title: first_heading(src).unwrap_or_default().to_string(),
            path,
            line: 1,
            location: Location::Active,
            req_status: None,
            ticket: None,
        });
        self.declare_doc_header(config, me, src);
    }

    /// Header lines under a document's `# Title`.
    fn declare_doc_header(&mut self, config: &Config, item: usize, src: &str) {
        let lines: Vec<&str> = src.lines().collect();
        if let Some(h) = lines.iter().position(|l| l.starts_with("# ")) {
            self.declare_header(config, item, &lines, h);
        }
    }

    /// A test file item, and the requirement-like tokens it mentions; they
    /// are resolved once every system's requirements are known.
    fn test(&mut self, sys: &SystemDecl, path: PathBuf, text: &str) {
        for (n, line) in text.lines().enumerate() {
            for token in line.split(|c: char| !(c.is_ascii_alphanumeric() || "-_:".contains(c))) {
                let token = token.trim_matches(|c| c == ':' || c == '-');
                if looks_like_requirement(token) && !self.mentions.iter().any(|(t, _)| t == token) {
                    self.mentions.push((token.to_string(), n + 1));
                }
            }
        }
        self.push(Item {
            system: sys.name.clone(),
            kind: Kind::Test,
            id: path.to_string_lossy().replace('\\', "/"),
            title: String::new(),
            path,
            line: 1,
            location: Location::Active,
            req_status: None,
            ticket: None,
        });
    }
}

/// One file of a `Workspace::write_all` batch, relative to the root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub path: PathBuf,
    /// The content read before the change; `None` for a file to create.
    pub expected: Option<String>,
    /// The new content; `None` deletes the file.
    pub text: Option<String>,
}

/// `.name.ext` beside `path`.
fn sibling(path: &Path, ext: &str) -> PathBuf {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    path.with_file_name(format!(".{name}.{ext}"))
}

/// The system owning `path` (SYS-002): the one with the deepest configured
/// item location containing it, otherwise the deepest declared path.
fn owner<'a>(config: &'a Config, path: &Path) -> Option<&'a SystemDecl> {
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
        }
        format!("{:016x}", h.finish())
    }
}

/// Modification time (ns since the epoch) and length from `meta`.
fn stamp(meta: Option<fs::Metadata>) -> (i64, u64) {
    meta.map_or((0, 0), |m| {
        let t = m
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_nanos() as i64);
        (t, m.len())
    })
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
        let Ok(entries) = fs::read_dir(abs) else {
            return;
        };
        for e in entries.flatten() {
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

/// `### AUTH-003: Title` at any heading level.
fn requirement_heading(line: &str) -> Option<(&str, &str)> {
    let rest = line.trim_start_matches('#');
    if rest.len() == line.len() || !rest.starts_with(' ') {
        return None;
    }
    let (id, title) = rest.trim_start().split_once(':')?;
    let (code, num) = id.rsplit_once('-')?;
    let valid = !code.is_empty()
        && code.chars().all(|c| c.is_ascii_uppercase())
        && !num.is_empty()
        && num.chars().all(|c| c.is_ascii_digit());
    valid.then(|| (id, title.trim()))
}

fn first_heading(src: &str) -> Option<&str> {
    src.lines()
        .find_map(|l| l.strip_prefix("# "))
        .map(str::trim)
}

/// `CODE-123`, optionally `system:CODE-123`.
fn looks_like_requirement(token: &str) -> bool {
    let id = token.rsplit(':').next().unwrap_or(token);
    id.split_once('-').is_some_and(|(code, num)| {
        !code.is_empty()
            && code.chars().all(|c| c.is_ascii_uppercase())
            && !num.is_empty()
            && num.chars().all(|c| c.is_ascii_digit())
    })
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
        for e in fs::read_dir(root.join(dir)).into_iter().flatten().flatten() {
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
            for e in fs::read_dir(abs).into_iter().flatten().flatten() {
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
            for e in fs::read_dir(root.join(dir)).into_iter().flatten().flatten() {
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
