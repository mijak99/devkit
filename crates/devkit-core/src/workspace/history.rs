//! Git history in the workspace: commits as items and the relations they carry.

use super::Workspace;
use super::parse::requirement_heading;
use super::sources::owner;
use crate::item::{Item, Kind, Location};
use crate::relations::{End, Relation};
use crate::{commits, git};
use std::collections::{BTreeSet, HashMap};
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
        let history = git::history(&self.root)?;
        let mut named: Vec<(&git::Commit, BTreeSet<usize>)> = Vec::new();
        for (n, c) in history.iter().enumerate() {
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
                named.push((c, tickets));
            }
            items.push(self.commit_item(c, short));
        }
        let docs = self.changed_documents(named.iter().map(|(c, _)| *c));
        for (c, tickets) in &named {
            let at = PathBuf::from(format!("commit {}", &c.hash[..c.hash.len().min(7)]));
            for t in tickets {
                // One relation per ticket and document, from the first commit.
                for d in docs[&c.hash].iter().filter(|d| changes.insert((*t, **d))) {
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

    /// The requirements, ADRs and design documents whose text each of
    /// `commits` changed, by its hash: a whole ADR or design document, and in
    /// a spec file each requirement whose section, in the file as committed,
    /// holds a changed line. Items are matched by their current path and ID.
    pub(crate) fn changed_documents<'a>(
        &self,
        commits: impl Iterator<Item = &'a git::Commit>,
    ) -> HashMap<String, BTreeSet<usize>> {
        let mut at: HashMap<&Path, Vec<usize>> = HashMap::new();
        for (n, i) in self.items.iter().enumerate() {
            at.entry(&i.path).or_default().push(n);
        }
        let mut out: HashMap<String, BTreeSet<usize>> = HashMap::new();
        let mut specs = BTreeSet::new();
        for c in commits {
            let docs = out.entry(c.hash.clone()).or_default();
            for f in &c.files {
                let Some(here) = at.get(Path::new(f)) else {
                    continue;
                };
                let any = |of: fn(Kind) -> bool| here.iter().any(|&n| of(self.items[n].kind));
                if any(|k| matches!(k, Kind::Adr | Kind::Design)) {
                    docs.extend(here);
                } else if any(|k| k == Kind::Requirement) {
                    specs.insert((c.hash.as_str(), f.as_str()));
                }
            }
        }
        for ((hash, path), change) in git::file_changes(&self.root, &specs) {
            let here = &at[Path::new(&path)];
            let docs = out.entry(hash).or_default();
            let headings: Vec<(usize, &str)> = change
                .text
                .lines()
                .enumerate()
                .filter_map(|(i, l)| requirement_heading(l).map(|(id, _)| (i + 1, id)))
                .collect();
            for (start, count) in change.lines {
                for line in start..start + count.max(1) {
                    if let Some((_, id)) = headings.iter().rev().find(|(h, _)| *h <= line) {
                        docs.extend(here.iter().copied().filter(|&n| self.items[n].id == *id));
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
