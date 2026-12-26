//! Search and filter facets (WEB-006, WEB-007).

use devkit_core::Workspace;
use devkit_core::item::Kind;
use devkit_core::releases;
use devkit_core::search::{self, Filter};
use serde_json::{Value as Json, json};
use std::collections::BTreeSet;

use crate::Ctx;
use crate::pages::named;
use crate::request::{location, open, param, system};

/// WEB-006: the ticket filters named in a query string.
pub(crate) fn filter_from(query: &str) -> Filter {
    let p = |k| param(query, k).filter(|v| !v.trim().is_empty());
    Filter {
        status: p("status"),
        label: p("label"),
        milestone: p("milestone"),
        assignee: p("assignee"),
        priority: p("priority"),
        release: p("release"),
    }
}

/// WEB-007: the systems named by `systems=a,b`; none named means all.
pub(crate) fn selected(ws: &Workspace, query: &str) -> Result<Vec<String>, (u16, String)> {
    let named: Vec<String> = param(query, "systems")
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if named.is_empty() {
        return Ok(ws.config.systems.iter().map(|s| s.name.clone()).collect());
    }
    for n in &named {
        system(ws, n)?;
    }
    Ok(named)
}

/// WEB-006, WEB-007: `devkit_core::search` over the selected systems.
pub(crate) fn search(ctx: &Ctx, query: &str) -> Result<Json, (u16, String)> {
    let ws = open(ctx)?;
    let q = search::Query::new(
        &param(query, "q").unwrap_or_default(),
        param(query, "kind").filter(|k| !k.is_empty()).as_deref(),
        selected(&ws, query)?,
        filter_from(query),
    )
    .map_err(|e| (400, e))?;
    let hits = search::search(&ws, &q);
    let results: Vec<Json> = hits
        .iter()
        .take(200)
        .map(|h| {
            let n = ws.items.iter().position(|i| std::ptr::eq(i, h.item));
            let mut v = named(&ws, n.expect("a hit is an item of the workspace"));
            v["location"] = json!(location(h.item.location));
            v["snippet"] = json!(h.snippet);
            v
        })
        .collect();
    Ok(json!({"total": hits.len(), "results": results}))
}

/// The values the ticket filters offer for the selected systems: configured
/// statuses first, then every value the tickets use, releases from the highest
/// version down.
pub(crate) fn facets(ctx: &Ctx, query: &str) -> Result<Json, (u16, String)> {
    let ws = open(ctx)?;
    let systems = selected(&ws, query)?;
    let mut statuses: Vec<String> = Vec::new();
    let mut add = |v: &str| {
        if !v.trim().is_empty() && !statuses.iter().any(|x| x.eq_ignore_ascii_case(v.trim())) {
            statuses.push(v.trim().to_string());
        }
    };
    for name in &systems {
        let cfg = ws
            .backlog_config(system(&ws, name)?)
            .map_err(|e| (500, e.to_string()))?;
        cfg.statuses.iter().for_each(|s| add(s));
    }
    let (mut labels, mut milestones, mut assignees, mut priorities, mut in_releases) = (
        BTreeSet::new(),
        BTreeSet::new(),
        BTreeSet::new(),
        BTreeSet::new(),
        BTreeSet::new(),
    );
    let tickets = ws
        .items
        .iter()
        .filter(|i| i.kind == Kind::Ticket && systems.contains(&i.system))
        .filter_map(|i| i.ticket.as_ref());
    for t in tickets {
        t.status.iter().for_each(|s| add(s));
        labels.extend(t.labels.iter().cloned());
        assignees.extend(t.assignee.iter().cloned());
        milestones.extend(t.milestone.iter().cloned());
        priorities.extend(t.priority.iter().cloned());
        in_releases.extend(t.release.iter().cloned());
    }
    let mut in_releases: Vec<String> = in_releases.into_iter().collect();
    in_releases.sort_by(|a, b| releases::compare(b, a));
    Ok(json!({
        "status": statuses, "label": labels, "milestone": milestones,
        "assignee": assignees, "priority": priorities, "release": in_releases,
    }))
}
