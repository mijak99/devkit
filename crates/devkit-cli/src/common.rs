//! Helpers the commands share: finding items, scoping, JSON output.

use devkit_core::{BacklogConfig, Item, Kind, Resolution, SystemDecl, TicketDoc, Workspace};
use serde_json::Value as Json;
use std::path::Path;

pub(crate) fn names(ws: &Workspace) -> String {
    let n: Vec<_> = ws.config.systems.iter().map(|s| s.name.as_str()).collect();
    n.join(", ")
}

pub(crate) fn no_system(ws: &Workspace) -> String {
    format!(
        "the working directory is in no system; pass --system or write the ID as system:ID (systems: {})",
        names(ws)
    )
}

pub(crate) fn config(ws: &Workspace, sys: &SystemDecl) -> Result<BacklogConfig, String> {
    ws.backlog_config(sys).map_err(|e| e.to_string())
}

/// The item `reference` names: `system:ID` anywhere, otherwise `ID` in the
/// scoped system, or in every system when there is none; only items of
/// `kind` when given, otherwise any item, and design documents and test
/// files by their path.
pub(crate) fn find<'a>(
    ws: &'a Workspace,
    scope: Option<&SystemDecl>,
    reference: &str,
    kind: Option<Kind>,
) -> Result<&'a Item, String> {
    let what = kind.map_or("item", Kind::name);
    let (systems, id): (Vec<&SystemDecl>, &str) = match reference.split_once(':') {
        Some((s, id)) => (
            vec![ws.system(s.trim()).ok_or_else(|| {
                format!(
                    "unknown system `{s}` in {reference}; systems: {}",
                    names(ws)
                )
            })?],
            id,
        ),
        None => (
            scope.map_or_else(|| ws.config.systems.iter().collect(), |s| vec![s]),
            reference,
        ),
    };
    let mut found = Vec::new();
    for sys in systems {
        // `3` is TASK-3 for tickets; anything else tries `0006` as written first.
        let ticket_id = config(ws, sys)?.ticket_id(id);
        let tries = if kind == Some(Kind::Ticket) {
            vec![ticket_id]
        } else {
            vec![id.to_string(), ticket_id]
        };
        for id in tries {
            match ws.resolve(&sys.name, &id) {
                Resolution::Found(i) => found.push(i),
                Resolution::Ambiguous(v) => found.extend(v),
                _ => continue,
            }
            break;
        }
    }
    if kind.is_none() && found.is_empty() {
        let path = reference.trim().replace('\\', "/");
        found.extend(ws.items.iter().filter(|i| slash(&i.path) == path));
    }
    found.retain(|i| kind.is_none_or(|k| i.kind == k));
    match found.as_slice() {
        [one] => Ok(one),
        [] => Err(format!("no {what} {reference}")),
        many => {
            let at: Vec<_> = many
                .iter()
                .map(|i| format!("{}:{} ({})", i.system, i.id, slash(&i.path)))
                .collect();
            Err(format!(
                "{reference} names several {what}s: {}; give system:ID or the file path, or renumber the duplicate",
                at.join(", ")
            ))
        }
    }
}

pub(crate) fn load(ws: &Workspace, item: &Item) -> Result<(String, TicketDoc), String> {
    let src = std::fs::read_to_string(ws.root.join(&item.path))
        .map_err(|e| format!("{}: cannot read: {e}", slash(&item.path)))?;
    let doc = TicketDoc::parse(&src);
    Ok((src, doc))
}

pub(crate) fn slash(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

// ---- reading ----

pub(crate) fn print_json(j: &Json) -> Result<(), String> {
    println!(
        "{}",
        serde_json::to_string_pretty(j).map_err(|e| e.to_string())?
    );
    Ok(())
}
