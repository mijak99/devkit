//! Ticket writes: create, edit, move and archive (WEB-002, WEB-003, WEB-005).

use devkit_core::tickets::{self, TicketEdit};
use devkit_core::workspace::Change;
use serde::Deserialize;
use serde_json::{Value as Json, json};

use crate::Ctx;
use crate::pages::detail;
use crate::request::{open, parse, read, system, ticket, version};

pub(crate) fn create(ctx: &Ctx, system_name: &str, body: &str) -> Result<Json, (u16, String)> {
    let edit: TicketEdit = parse(body)?;
    let ws = open(ctx)?;
    let sys = system(&ws, system_name)?;
    let (id, path, text) = tickets::create(&ws, sys, &edit).map_err(|e| (400, e))?;
    let change = Change {
        path,
        expected: None,
        text: Some(text.clone()),
    };
    let saved = tickets::save(&ws, sys, &[change], &format!("create {id}"), &id)
        .map_err(|e| (409, e.to_string()))?;
    let ws = open(ctx)?;
    let item = ticket(&ws, system_name, &id)?;
    Ok(with_saved(detail(&ws, item, &text), &saved))
}

/// What the engine did besides writing, for the page: the commit made, or
/// why there is none although `auto_commit` is on (WEB-018).
pub(crate) fn with_saved(mut v: Json, saved: &tickets::Saved) -> Json {
    if let Some(c) = &saved.committed {
        v["committed"] = json!(c);
    }
    if let Some(w) = &saved.warning {
        v["warning"] = json!(w);
    }
    v
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Update {
    version: String,
    edit: TicketEdit,
}

/// WEB-003, WEB-005: an edit based on an older version is refused (409)
/// with the current ticket.
pub(crate) fn update(
    ctx: &Ctx,
    system_name: &str,
    id: &str,
    body: &str,
) -> Result<(u16, Json), (u16, String)> {
    let u: Update = parse(body)?;
    let ws = open(ctx)?;
    let item = ticket(&ws, system_name, id)?;
    let sys = system(&ws, system_name)?;
    let src = read(&ws, item)?;
    let stale = |current: &str| {
        (
            409,
            json!({"error": "the ticket changed on disk after it was opened", "current": detail(&ws, item, current)}),
        )
    };
    if version(&src) != u.version {
        return Ok(stale(&src));
    }
    let text = tickets::edit(&ws, sys, &src, &u.edit).map_err(|e| (400, e))?;
    let change = Change {
        path: item.path.clone(),
        expected: Some(src.clone()),
        text: Some(text.clone()),
    };
    match tickets::save(
        &ws,
        sys,
        &[change],
        &format!("update {}", item.id),
        &item.id,
    ) {
        Ok(saved) => Ok((200, with_saved(detail(&ws, item, &text), &saved))),
        Err(devkit_core::Error::Changed(_)) => Ok(stale(&read(&ws, item)?)),
        Err(e) => Err((500, e.to_string())),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Move {
    status: String,
    /// Within the column: the ticket it now follows, if any.
    after: Option<String>,
    /// Within the column: the ticket it now precedes, when `after` is not
    /// given.
    before: Option<String>,
}

/// WEB-002: see `tickets::move_ticket`.
pub(crate) fn move_ticket(
    ctx: &Ctx,
    system_name: &str,
    id: &str,
    body: &str,
) -> Result<Json, (u16, String)> {
    let m: Move = parse(body)?;
    let ws = open(ctx)?;
    let sys = system(&ws, system_name)?;
    let item = ticket(&ws, system_name, id)?;
    let (status, changes) = tickets::move_ticket(
        &ws,
        sys,
        item,
        &m.status,
        m.after.as_deref(),
        m.before.as_deref(),
    )
    .map_err(|e| match e {
        tickets::MoveError::Refused(m) => (400, m),
        tickets::MoveError::Failed(m) => (500, m),
    })?;
    let saved = tickets::save(&ws, sys, &changes, &format!("update {}", item.id), &item.id)
        .map_err(|e| (409, e.to_string()))?;
    Ok(with_saved(
        json!({"moved": item.id, "status": status, "written": changes.len()}),
        &saved,
    ))
}

/// CLI-007 through the web: the ticket's file moves to or from the archive.
pub(crate) fn archive(
    ctx: &Ctx,
    system_name: &str,
    id: &str,
    archived: bool,
) -> Result<Json, (u16, String)> {
    let ws = open(ctx)?;
    let sys = system(&ws, system_name)?;
    let item = ticket(&ws, system_name, id)?;
    let (to, changes) = tickets::archive(&ws, sys, item, archived).map_err(|e| (400, e))?;
    let what = format!(
        "{} {}",
        if archived { "archive" } else { "unarchive" },
        item.id
    );
    let saved =
        tickets::save(&ws, sys, &changes, &what, &item.id).map_err(|e| (409, e.to_string()))?;
    Ok(with_saved(
        json!({"id": item.id, "path": to.to_string_lossy().replace('\\', "/")}),
        &saved,
    ))
}
