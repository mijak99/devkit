//! An item's relations as a star: the item and the items it is directly
//! related to, with one labelled arrow per relation (WEB-014, TUI-009). The
//! web page draws it as mermaid and the terminal as boxes; the rules that
//! decide what it holds are here, so the two cannot differ.

use crate::Workspace;
use crate::relations::{End, Link};
use std::collections::HashMap;

/// Related ends drawn at most; the rest are counted.
pub const LIMIT: usize = 25;
/// Types whose source is the later artifact (a commit implements a ticket,
/// a test verifies a requirement), drawn reversed so the graph reads in the
/// order the work happens.
// ponytail: names, not a field on the type; add one if custom types need it.
const LATER_FIRST: &[&str] = &["implements", "verifies", "covers", "supersedes"];
/// Characters of a title kept in a label.
const TITLE: usize = 40;

/// How an item is named in a graph.
pub struct Label {
    /// `system:ID` when the repository has several systems.
    pub id: String,
    /// Cut to 40 characters, with an ellipsis.
    pub title: String,
    pub status: Option<String>,
}

pub struct Edge {
    /// Index into `Star::ends`.
    pub end: usize,
    /// The name the arrow carries.
    pub name: String,
    /// The arrow points at the item, from `end`: `end` is drawn before it.
    pub incoming: bool,
}

pub struct Star<'a> {
    /// The related ends drawn, in order of first appearance.
    pub ends: Vec<&'a End>,
    pub edges: Vec<Edge>,
    /// Related ends beyond the limit, not drawn.
    pub omitted: usize,
    /// Whether the item is a ticket in its system's last status.
    pub done: bool,
    /// The same for each of `ends`.
    pub ends_done: Vec<bool>,
}

pub fn label(ws: &Workspace, i: usize) -> Label {
    let it = &ws.items[i];
    let id = if ws.config.systems.len() > 1 && !it.system.is_empty() {
        format!("{}:{}", it.system, it.id)
    } else {
        it.id.clone()
    };
    let mut title: String = it.title.chars().take(TITLE).collect();
    if it.title.chars().count() > TITLE {
        title.push('…');
    }
    Label {
        id,
        title,
        status: it.ticket.as_ref().and_then(|t| t.status.clone()),
    }
}

/// The star of item `n` with `links` (`Workspace::links(n)`). A ticket is
/// done in its system's last configured status, as planning counts it.
pub fn star<'a>(ws: &Workspace, n: usize, links: &[Link<'a>]) -> Star<'a> {
    let mut last: HashMap<&str, Option<String>> = HashMap::new();
    let mut done = |i: usize| {
        let it = &ws.items[i];
        let Some(st) = it.ticket.as_ref().and_then(|t| t.status.as_deref()) else {
            return false;
        };
        let last = last.entry(&it.system).or_insert_with(|| {
            let sys = ws.config.systems.iter().find(|s| s.name == it.system)?;
            ws.backlog_config(sys).ok()?.statuses.last().cloned()
        });
        last.as_deref().is_some_and(|l| l.eq_ignore_ascii_case(st))
    };
    let mut ends: Vec<&End> = Vec::new();
    let mut beyond: Vec<&End> = Vec::new();
    let mut edges: Vec<Edge> = Vec::new();
    let mut omitted = 0;
    for l in links {
        let incoming = !std::ptr::eq(l.other, &l.relation.to);
        // An incoming edge points at the item, from the left, so it carries
        // the type's own name: `TASK-1 blocks` this item.
        let (name, incoming) = match ws.config.relation(&l.relation.name) {
            Some((t, _)) if LATER_FIRST.contains(&t.name.as_str()) => {
                (t.reverse.as_str(), !incoming)
            }
            Some((t, _)) if incoming => (t.name.as_str(), incoming),
            _ => (l.name, incoming),
        };
        let end = match ends.iter().position(|e| **e == *l.other) {
            Some(k) => k,
            None if beyond.contains(&l.other) => continue,
            None if ends.len() < LIMIT => {
                ends.push(l.other);
                ends.len() - 1
            }
            None => {
                omitted += 1;
                beyond.push(l.other);
                continue;
            }
        };
        if !edges
            .iter()
            .any(|e| e.end == end && e.name == name && e.incoming == incoming)
        {
            edges.push(Edge {
                end,
                name: name.to_string(),
                incoming,
            });
        }
    }
    let ends_done = ends
        .iter()
        .map(|e| matches!(e, End::Item(i) if done(*i)))
        .collect();
    Star {
        ends,
        edges,
        omitted,
        done: done(n),
        ends_done,
    }
}
