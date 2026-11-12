//! Trace and matrix over a workspace's relations.
//!
//! A chain of relations keeps one direction: from an item, outgoing chains
//! follow only outgoing relations and incoming chains only incoming ones.
//! Mixing directions would connect nearly everything (a requirement, the ADR
//! covering it, every other requirement that ADR covers, their tests...).

use devkit_core::{End, Kind, ReqStatus, Workspace};
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Out,
    In,
}

/// One relation reached by `trace`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// 1 for the traced item's own relations.
    pub depth: usize,
    pub dir: Dir,
    /// The relation's name as seen from `from`.
    pub name: String,
    pub from: usize,
    pub to: End,
    /// The step that reached `from`, if `from` is not the traced item.
    pub parent: Option<usize>,
}

/// The relations of `item`, followed transitively up to `depth` hops
/// (TRACE-001). Steps are depth-first, so each comes after the step that
/// reached it. An item reached twice is expanded only the first time.
pub fn trace(ws: &Workspace, item: usize, depth: usize) -> Vec<Step> {
    let mut steps = Vec::new();
    for dir in [Dir::Out, Dir::In] {
        let mut seen = HashSet::from([item]);
        walk(ws, item, dir, 1, depth, None, &mut seen, &mut steps);
    }
    steps
}

#[allow(clippy::too_many_arguments)]
fn walk(
    ws: &Workspace,
    at: usize,
    dir: Dir,
    depth: usize,
    max: usize,
    parent: Option<usize>,
    seen: &mut HashSet<usize>,
    steps: &mut Vec<Step>,
) {
    if depth > max {
        return;
    }
    for l in ws.links(at) {
        if direction(l.relation.from == End::Item(at)) != dir {
            continue;
        }
        steps.push(Step {
            depth,
            dir,
            name: l.name.to_string(),
            from: at,
            to: l.other.clone(),
            parent,
        });
        let me = steps.len() - 1;
        if let End::Item(next) = l.other
            && seen.insert(*next)
        {
            walk(ws, *next, dir, depth + 1, max, Some(me), seen, steps);
        }
    }
}

fn direction(outgoing: bool) -> Dir {
    if outgoing { Dir::Out } else { Dir::In }
}

/// A target item reached from a matrix source, and the hops there: each the
/// relation's name as seen from the previous item, and the item reached.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub target: usize,
    pub path: Vec<(String, usize)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub source: usize,
    /// Empty for a gap.
    pub hits: Vec<Hit>,
}

/// Every item of kind `from` with every item of kind `to` reachable from it
/// along one direction, by a shortest path (TRACE-002). The search does not
/// continue past a `to` item. `future` requirements are left out at both
/// ends unless `future` is set.
pub fn matrix(ws: &Workspace, from: Kind, to: Kind, future: bool) -> Vec<Row> {
    let included = |i: usize| future || ws.items[i].req_status != Some(ReqStatus::Future);
    (0..ws.items.len())
        .filter(|&i| ws.items[i].kind == from && included(i))
        .map(|source| {
            let mut hits: Vec<Hit> = Vec::new();
            for dir in [Dir::Out, Dir::In] {
                let mut prev: HashMap<usize, (usize, String)> = HashMap::new();
                let mut seen = HashSet::from([source]);
                let mut queue = VecDeque::from([source]);
                while let Some(at) = queue.pop_front() {
                    for l in ws.links(at) {
                        let End::Item(next) = *l.other else { continue };
                        if direction(l.relation.from == End::Item(at)) != dir || !seen.insert(next)
                        {
                            continue;
                        }
                        prev.insert(next, (at, l.name.to_string()));
                        if ws.items[next].kind != to {
                            queue.push_back(next);
                        } else if included(next) && !hits.iter().any(|h| h.target == next) {
                            hits.push(Hit {
                                target: next,
                                path: path_to(&prev, source, next),
                            });
                        }
                    }
                }
            }
            hits.sort_by(|a, b| ws.items[a.target].id.cmp(&ws.items[b.target].id));
            Row { source, hits }
        })
        .collect()
}

fn path_to(
    prev: &HashMap<usize, (usize, String)>,
    source: usize,
    target: usize,
) -> Vec<(String, usize)> {
    let mut path = Vec::new();
    let mut at = target;
    while at != source {
        let (p, name) = &prev[&at];
        path.push((name.clone(), at));
        at = *p;
    }
    path.reverse();
    path
}
