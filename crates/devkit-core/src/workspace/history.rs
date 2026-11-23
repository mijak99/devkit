//! Git history in the workspace: commits as items and the relations they carry.

use super::Workspace;
use super::parse::requirement_heading;
use super::sources::owner;
use crate::item::{Item, Kind, Location};
use crate::relations::{End, Relation};
use crate::{commits, git};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

impl Workspace {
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
            relations.extend(implements(me, &at, &refs));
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
            items.push(self.commit_item(c, short));
        }
        self.items.extend(items);
        self.relations.extend(relations);
        self.index_relations();
        Ok(())
    }

    /// Commit `c` as an item, belonging to a system when all the files it
    /// touches do.
    fn commit_item(&self, c: &git::Commit, short: String) -> Item {
        let owners: BTreeSet<&str> = c
            .files
            .iter()
            .filter_map(|f| owner(&self.config, Path::new(f)).map(|s| s.name.as_str()))
            .collect();
        Item {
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
        }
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
}

/// An `implements` relation from commit `me` to each item a reference of its
/// message names; a reference naming nothing is kept as `End::Missing`.
fn implements(me: usize, at: &Path, refs: &[commits::Reference]) -> Vec<Relation> {
    let mut out = Vec::new();
    for r in refs {
        let ends: Vec<End> = if r.targets.is_empty() {
            vec![End::Missing(r.text.clone())]
        } else {
            r.targets.iter().map(|t| End::Item(*t)).collect()
        };
        out.extend(ends.into_iter().map(|to| Relation {
            name: "implements".into(),
            from: End::Item(me),
            to,
            path: at.to_path_buf(),
            line: 0,
        }));
    }
    out
}
