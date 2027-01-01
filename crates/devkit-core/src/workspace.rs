//! A repository opened through its `devkit.toml`: systems, their items,
//! relations, and reference resolution.
//!
//! Opening runs in three steps so that an index can cache the middle one:
//! `sources` lists the files to read (no file is opened), `parse` turns one
//! file into a `FileRecord` that depends on no other file, and `assemble`
//! joins the records and resolves references between them.

mod history;
mod parse;
mod sources;
mod write;

pub(crate) use parse::adr_number;
use sources::owner;
pub use sources::remember_walks;
pub(crate) use sources::stamp;
pub use write::Change;

use crate::config::{self, Config, ConfigError, SystemDecl};
use crate::item::{Item, Kind, Location, Problem};
use crate::relations::{End, Link, Relation};
use crate::{BacklogConfig, git};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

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
    /// ADR files a design document links to, with the line of the first link.
    cites: Vec<(PathBuf, usize)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Decl {
    item: usize,
    /// A type's name or reverse name, as written.
    name: String,
    reference: String,
    line: usize,
}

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
        let mut cites = Vec::new();
        for r in records {
            let base = ws.items.len();
            ws.items.extend(r.items);
            ws.problems.extend(r.problems);
            decls.extend(r.decls.into_iter().map(|d| Decl {
                item: d.item + base,
                ..d
            }));
            mentions.extend(r.mentions.into_iter().map(|(t, line)| (base, t, line)));
            cites.extend(r.cites.into_iter().map(|(p, line)| (base, p, line)));
        }
        for (n, i) in ws.items.iter().enumerate() {
            ws.by_id
                .entry((i.system.clone(), i.id.to_lowercase()))
                .or_default()
                .push(n);
        }
        ws.link(decls);
        ws.verify(mentions);
        ws.cite(cites);
        ws.index_relations();
        ws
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

    /// Whether another item of the same kind in the same system has the ID of
    /// item `n`, so that the ID alone does not name it.
    pub fn shares_id(&self, n: usize) -> bool {
        let item = &self.items[n];
        let same = self.indices(&item.system, &item.id).unwrap_or_default();
        let kind = |i: &&usize| self.items[**i].kind == item.kind;
        same.iter().filter(kind).count() > 1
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

    /// The status that means done in `system`: its last configured one.
    pub fn done_status(&self, system: &str) -> crate::Result<Option<String>> {
        let Some(sys) = self.system(system) else {
            return Ok(None);
        };
        Ok(self.backlog_config(sys)?.statuses.last().cloned())
    }

    /// The highest `PREFIX-n` ticket number in `sys`, completed and archived
    /// tickets and those on other branches included, plus one (IDS-001,
    /// IDS-002).
    pub fn next_ticket_id(&self, sys: &SystemDecl, prefix: &str) -> Result<String, String> {
        let prefix = format!("{}-", prefix.to_uppercase());
        let number = |id: &str| id.to_uppercase().strip_prefix(&prefix)?.parse::<u64>().ok();
        let folders =
            ["tasks", "completed", "archive/tasks"].map(|f| sys.locations.backlog.join(f));
        let committed = git::added_files(&self.root, &folders)?;
        let max = self
            .items_of(&sys.name)
            .filter(|i| i.kind == Kind::Ticket)
            .filter_map(|i| number(&i.id))
            // `task-12 - Title.md`
            .chain(committed.iter().filter_map(|f| {
                let name = f.file_stem()?.to_str()?;
                number(name.split(" - ").next()?)
            }))
            .max()
            .unwrap_or(0);
        Ok(format!("{prefix}{}", max + 1))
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

    /// A `cites` relation from a design document to each ADR it links to
    /// (LINK-007). The file tells apart ADRs that share a number.
    fn cite(&mut self, cites: Vec<(usize, PathBuf, usize)>) {
        for (doc, path, line) in cites {
            let adr = self
                .items
                .iter()
                .position(|i| i.kind == Kind::Adr && i.path == path);
            let (from, to) = (
                End::Item(doc),
                adr.map_or_else(
                    || End::Missing(path.to_string_lossy().replace('\\', "/")),
                    End::Item,
                ),
            );
            // a `Cites:` header line may name it already
            if self
                .relations
                .iter()
                .any(|r| r.name == "cites" && r.from == from && r.to == to)
            {
                continue;
            }
            self.relations.push(Relation {
                name: "cites".into(),
                from,
                to,
                path: self.items[doc].path.clone(),
                line,
            });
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
