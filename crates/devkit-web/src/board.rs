//! The board, planning and release views (WEB-002, WEB-006, WEB-012).

use devkit_core::item::{Item, Kind, Location};
use devkit_core::releases;
use devkit_core::tickets;
use serde::Deserialize;
use serde_json::{Value as Json, json};

use crate::Ctx;
use crate::config::active_milestones;
use crate::find::filter_from;
use crate::request::{location, open, param, parse, system};

pub(crate) fn board(ctx: &Ctx, query: &str) -> Result<Json, (u16, String)> {
    let ws = open(ctx)?;
    let name = param(query, "system")
        .filter(|s| !s.is_empty())
        .or_else(|| ctx.home.clone())
        .unwrap_or_else(|| ws.config.systems[0].name.clone());
    let sys = system(&ws, &name)?;
    let cfg = ws.backlog_config(sys).map_err(|e| (500, e.to_string()))?;
    let flag = |k: &str| param(query, k).is_some_and(|v| v == "1" || v == "true");
    let (completed, archived) = (flag("completed"), flag("archived"));
    let filter = filter_from(query);
    let mut items: Vec<&Item> = ws
        .items_of(&sys.name)
        .filter(|i| i.kind == Kind::Ticket)
        .filter(|i| match i.location {
            Location::Active => true,
            Location::Completed => completed,
            Location::Archived => archived,
        })
        .filter(|i| filter.matches(i.ticket.as_ref()))
        .collect();
    items.sort_by_key(|i| tickets::order(i));
    let mut statuses = cfg.statuses.clone();
    for i in &items {
        if let Some(s) = i.ticket.as_ref().and_then(|t| t.status.clone())
            && !statuses.iter().any(|x| x.eq_ignore_ascii_case(&s))
        {
            statuses.push(s);
        }
    }
    let cards: Vec<Json> = items.iter().map(|i| card(i)).collect();
    let systems: Vec<&str> = ws.config.systems.iter().map(|s| s.name.as_str()).collect();
    Ok(json!({
        "systems": systems, "system": sys.name, "statuses": statuses,
        "default_status": cfg.default_status, "tickets": cards,
    }))
}

/// A ticket's fields as a board or planning card shows them.
pub(crate) fn card(i: &Item) -> Json {
    let t = i.ticket.clone().unwrap_or_default();
    json!({
        "system": i.system, "id": i.id, "title": i.title, "status": t.status, "priority": t.priority,
        "labels": t.labels, "assignee": t.assignee, "milestone": t.milestone,
        "ac_done": t.ac_done, "ac_total": t.ac_total, "ordinal": t.ordinal,
        "location": location(i.location),
    })
}

/// A planning column: the value a drop writes (empty for none), the active
/// milestone's ID and title, or the value as written when it names none.
pub(crate) struct Column {
    key: String,
    id: Option<String>,
    title: String,
}

/// WEB-011: one column for tickets without a milestone, one per active
/// milestone in ID order, then one per milestone value naming no active
/// milestone. Progress counts active and completed tickets whatever the
/// filters show; done is the last configured status.
pub(crate) fn planning(ctx: &Ctx, query: &str) -> Result<Json, (u16, String)> {
    let ws = open(ctx)?;
    let name = param(query, "system")
        .filter(|s| !s.is_empty())
        .or_else(|| ctx.home.clone())
        .unwrap_or_else(|| ws.config.systems[0].name.clone());
    let sys = system(&ws, &name)?;
    let cfg = ws.backlog_config(sys).map_err(|e| (500, e.to_string()))?;
    let done = cfg.statuses.last().cloned().unwrap_or_default();
    let flag = |k: &str| param(query, k).is_some_and(|v| v == "1" || v == "true");
    let (completed, archived) = (flag("completed"), flag("archived"));
    let filter = filter_from(query);
    let same = |a: &str, b: &str| a.trim().eq_ignore_ascii_case(b.trim());
    let mut columns = vec![Column {
        key: String::new(),
        id: None,
        title: "No milestone".into(),
    }];
    columns.extend(active_milestones(&ws, &sys.name).iter().map(|m| Column {
        key: m.id.clone(),
        id: Some(m.id.clone()),
        title: m.title.clone(),
    }));
    // A ticket's milestone names a column by its key, or by an active milestone's title.
    let column_of = |columns: &[Column], m: &str| {
        columns
            .iter()
            .position(|c| same(&c.key, m) || c.id.is_some() && same(&c.title, m))
    };
    let milestone = |i: &Item| {
        i.ticket
            .as_ref()
            .and_then(|t| t.milestone.as_deref())
            .unwrap_or("")
            .trim()
            .to_string()
    };
    let tickets: Vec<&Item> = ws
        .items_of(&sys.name)
        .filter(|i| i.kind == Kind::Ticket)
        .collect();
    let counted = |i: &Item| i.location != Location::Archived;
    let shown = |i: &Item| {
        (match i.location {
            Location::Active => true,
            Location::Completed => completed,
            Location::Archived => archived,
        }) && filter.matches(i.ticket.as_ref())
    };
    // A closed milestone's value gets no column unless archived items are shown.
    let closed: Vec<&Item> = ws
        .items_of(&sys.name)
        .filter(|i| i.kind == Kind::Milestone && i.location == Location::Archived)
        .collect();
    let is_closed = |m: &str| closed.iter().any(|c| same(&c.id, m) || same(&c.title, m));
    for i in &tickets {
        let m = milestone(i);
        if (counted(i) || shown(i))
            && column_of(&columns, &m).is_none()
            && (archived || !is_closed(&m))
        {
            columns.push(Column {
                key: m.clone(),
                id: None,
                title: m,
            });
        }
    }
    let status = |i: &Item| {
        i.ticket
            .as_ref()
            .and_then(|t| t.status.clone())
            .unwrap_or_default()
    };
    let rank = |i: &Item| {
        cfg.statuses
            .iter()
            .position(|s| same(s, &status(i)))
            .unwrap_or(cfg.statuses.len())
    };
    let mut out = Vec::new();
    for (n, c) in columns.iter().enumerate() {
        let mine: Vec<&Item> = tickets
            .iter()
            .copied()
            .filter(|i| column_of(&columns, &milestone(i)) == Some(n))
            .collect();
        let total = mine.iter().filter(|i| counted(i)).count();
        let finished = mine
            .iter()
            .filter(|i| counted(i) && same(&status(i), &done))
            .count();
        let mut cards: Vec<&Item> = mine.into_iter().filter(|i| shown(i)).collect();
        cards.sort_by_key(|i| (rank(i), tickets::order(i)));
        out.push(json!({
            "key": c.key, "id": c.id, "title": c.title, "done": finished, "total": total,
            "all_done": c.id.is_some() && total > 0 && finished == total,
            "tickets": cards.iter().map(|i| card(i)).collect::<Vec<_>>(),
        }));
    }
    Ok(json!({"system": sys.name, "done_status": done, "columns": out}))
}

/// WEB-012: tags HEAD as a release, as `release create` does; the page shows the push command.
pub(crate) fn create_release(
    ctx: &Ctx,
    system_name: &str,
    body: &str,
) -> Result<Json, (u16, String)> {
    #[derive(Deserialize)]
    struct New {
        version: String,
        notes: Option<String>,
    }
    let e: New = parse(body)?;
    let ws = open(ctx)?;
    let sys = system(&ws, system_name)?;
    let version = e.version.trim();
    let c = releases::create(&ws, &sys.name, version, e.notes.as_deref()).map_err(|e| (422, e))?;
    Ok(
        json!({"system": sys.name, "version": version, "tag": c.tag, "commit": c.commit,
              "warnings": c.warnings}),
    )
}

/// WEB-012: without a version, the system's releases, newest first; with
/// one (`-` for the unreleased changes), the release as `release notes`
/// gives it.
pub(crate) fn release(
    ctx: &Ctx,
    system_name: &str,
    version: Option<&str>,
) -> Result<Json, (u16, String)> {
    let ws = open(ctx)?;
    let sys = system(&ws, system_name)?;
    let Some(version) = version else {
        let (versions, error) = match releases::versions(&ws, &sys.name) {
            Ok(v) => (v, None),
            Err(e) => (Vec::new(), Some(e)),
        };
        return Ok(json!({"system": sys.name, "versions": versions, "error": error}));
    };
    let version = Some(version).filter(|v| *v != "-");
    let r = releases::release(&ws, &sys.name, version).map_err(|e| (422, e))?;
    let item = |n: usize| {
        let i = &ws.items[n];
        json!({"system": i.system, "kind": i.kind.name(), "id": i.id, "title": i.title,
               "status": i.ticket.as_ref().and_then(|t| t.status.clone())})
    };
    let entry = |t: usize, reqs: &std::collections::BTreeSet<usize>| json!({"ticket": item(t), "requirements": reqs.iter().map(|q| item(*q)).collect::<Vec<_>>()});
    let partial: Vec<Json> = r
        .partly(&ws)
        .iter()
        .map(|t| entry(*t, &r.partial[t]))
        .collect();
    let groups: Vec<Json> = r
        .groups(&ws)
        .iter()
        .map(|(c, ts)| {
            let tickets: Vec<Json> = ts.iter().map(|t| entry(*t, &r.shipped[t])).collect();
            json!({"label": c, "tickets": tickets})
        })
        .collect();
    let commits: Vec<Json> = r
        .commits
        .iter()
        .map(|c| json!({"hash": c.hash, "subject": c.subject, "tickets": c.tickets.iter().map(|t| ws.items[*t].id.clone()).collect::<Vec<_>>()}))
        .collect();
    let message = match version {
        Some(v) => releases::message(&ws, &sys.name, v).map_err(|e| (422, e))?,
        None => None,
    };
    Ok(json!({
        "system": r.system, "version": r.version, "tag": r.tag, "previous": r.previous,
        "suggested_version": releases::suggest(&ws, &r), "message": message,
        "generated": version.is_none().then(|| r.notes(&ws)),
        "groups": groups, "partly_included": partial, "commits": commits,
    }))
}
