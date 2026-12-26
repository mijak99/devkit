//! Item pages: text, relations and rendered Markdown (WEB-008, WEB-010).

use devkit_core::item::{Item, Kind, ReqStatus};
use devkit_core::relations;
use devkit_core::search;
use devkit_core::{Checklist, End, Resolution, Section, TicketDoc, Workspace};
use serde_json::{Value as Json, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::request::{decode, location, open, param, version};
use crate::{Ctx, graph, markdown};

/// One end of a relation as the page links it.
pub(crate) fn end(ws: &Workspace, e: &End) -> Json {
    match e {
        End::Item(n) => named(ws, *n),
        End::Missing(r) => json!({"missing": r}),
    }
}

/// Item `n` as a page links it, with the file and line that tell it apart
/// when its ID is shared.
pub(crate) fn named(ws: &Workspace, n: usize) -> Json {
    let i = &ws.items[n];
    let mut v = json!({"system": i.system, "kind": i.kind.name(), "id": i.id, "title": i.title});
    if ws.shares_id(n) {
        v["file"] = json!(i.path.to_string_lossy().replace('\\', "/"));
        v["line"] = json!(i.line);
    }
    v
}

/// WEB-008: an item, its text and its relations in both directions,
/// outgoing first, with the git history as `trace` reads it. `-` stands for
/// the empty system of a commit touching several systems.
pub(crate) fn page(
    ctx: &Ctx,
    system_name: &str,
    kind: &str,
    id: &str,
    query: &str,
) -> Result<Json, (u16, String)> {
    let mut ws = open(ctx)?;
    ws.add_history().map_err(|e| (500, e))?;
    let kind = Kind::from_name(kind).ok_or_else(|| (404, format!("no item kind `{kind}`")))?;
    let sys = if system_name == "-" { "" } else { system_name };
    // With `file` and `line`, the one of several items sharing the ID.
    let file = param(query, "file");
    let line = param(query, "line").and_then(|l| l.parse::<usize>().ok());
    let n = ws
        .items
        .iter()
        // A commit is found by its hash alone: a release lists it without its system.
        .position(|i| {
            (i.system == sys || kind == Kind::Commit)
                && i.kind == kind
                && i.id.eq_ignore_ascii_case(id)
                && file.as_ref().is_none_or(|f| i.path == Path::new(f))
                && line.is_none_or(|l| i.line == l)
        })
        .ok_or_else(|| (404, format!("no {} {system_name}:{id}", kind.name())))?;
    let item = &ws.items[n];
    let text = search::content(&ws, item, &mut HashMap::new()).map_err(|e| (500, e))?;
    let html = (item.kind != Kind::Commit && item.path.extension().is_some_and(|e| e == "md"))
        .then(|| rendered(&ws, item, &text));
    let links = ws.links(n);
    let relations: Vec<Json> = links
        .iter()
        .map(|l| json!({"name": l.name, "other": end(&ws, l.other)}))
        .collect();
    let graph = graph::graph(&ws, n, &links);
    let req_status = item.req_status.as_ref().map(|s| match s {
        ReqStatus::Approved => "approved".to_string(),
        ReqStatus::Future => "future".to_string(),
        ReqStatus::Other(s) => s.clone(),
        ReqStatus::Missing => "missing".to_string(),
    });
    Ok(json!({
        "system": item.system, "kind": kind.name(), "id": item.id, "title": item.title,
        "path": item.path.to_string_lossy().replace('\\', "/"), "line": item.line,
        "location": location(item.location), "req_status": req_status,
        "status": item.ticket.as_ref().and_then(|t| t.status.clone()),
        "content": text, "html": html, "relations": relations, "graph": graph,
    }))
}

/// WEB-010: `text` of `item` as HTML, IDs of other items resolved as `item`
/// would resolve them and relative links to item files leading to those
/// items' pages.
pub(crate) fn rendered(ws: &Workspace, item: &Item, text: &str) -> String {
    let dir = item.path.parent().unwrap_or(Path::new(""));
    markdown::render(
        text,
        |word| match ws.resolve(&item.system, word) {
            Resolution::Found(i) if !std::ptr::eq(i, item) => Some(href(i)),
            _ => None,
        },
        |link| {
            let mut path = PathBuf::new();
            for c in dir.join(decode(link)).components() {
                match c {
                    std::path::Component::ParentDir => _ = path.pop(),
                    std::path::Component::Normal(p) => path.push(p),
                    _ => {}
                }
            }
            ws.items
                .iter()
                .find(|i| i.path == path && !matches!(i.kind, Kind::Requirement | Kind::Commit))
                .map(href)
        },
    )
}

/// The page address of `i`.
pub(crate) fn href(i: &Item) -> String {
    let sys = if i.system.is_empty() { "-" } else { &i.system };
    format!("#/item/{}/{}/{}", encode(sys), i.kind.name(), encode(&i.id))
}

/// `s` percent-encoded as one URL path segment, as the page's `encodeURIComponent`.
pub(crate) fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Every field of a ticket, read from the file's `text`, with its text sections rendered (WEB-010).
pub(crate) fn detail(ws: &Workspace, item: &Item, text: &str) -> Json {
    let doc = TicketDoc::parse(text);
    let fm = doc.frontmatter();
    let s = |k: &str| fm.and_then(|f| f.get_str(k).ok().flatten());
    let l = |k: &str| fm.and_then(|f| f.get_list(k).ok()).unwrap_or_default();
    let blockers = fm.map(relations::blockers).unwrap_or_default();
    let body = doc.body();
    let items = |c| {
        body.checklist(c)
            .iter()
            .map(|i| json!({"index": i.index, "checked": i.checked, "text": i.text}))
            .collect::<Vec<_>>()
    };
    let r = |s: Section| body.section(s).map(|t| rendered(ws, item, &t));
    let html = json!({
        "description": r(Section::Description), "plan": r(Section::Plan),
        "notes": r(Section::Notes), "final_summary": r(Section::FinalSummary),
    });
    json!({
        "system": item.system, "id": item.id, "location": location(item.location),
        "path": item.path.to_string_lossy().replace('\\', "/"), "version": version(text),
        "title": s("title").unwrap_or_default(), "status": s("status"), "priority": s("priority"),
        "labels": l("labels"), "assignee": l("assignee"), "milestone": s("milestone"),
        "dependencies": blockers,
        "description": body.section(Section::Description), "plan": body.section(Section::Plan),
        "notes": body.section(Section::Notes), "final_summary": body.section(Section::FinalSummary),
        "acceptance_criteria": items(Checklist::AcceptanceCriteria),
        "definition_of_done": items(Checklist::DefinitionOfDone),
        "html": html,
    })
}
