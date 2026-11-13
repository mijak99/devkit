//! Creating, editing and ordering tickets: the one implementation behind
//! the CLI's `task create`/`task edit` and the web UI (WEB-004).

use crate::backlog::{now_utc, ticket_file_name};
use crate::item::{Item, Location};
use crate::relations::set_blockers;
use crate::workspace::Change;
use crate::{BacklogConfig, Checklist, Section, SystemDecl, TicketDoc, Value, Workspace};
use serde::Deserialize;
use std::path::PathBuf;

/// The changes to make to a ticket; `None` and empty lists leave a field
/// as it is. The CLI fills it from flags, the web UI from its form.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TicketEdit {
    pub title: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
    /// Replaces the labels.
    pub labels: Option<Vec<String>>,
    pub add_labels: Vec<String>,
    pub remove_labels: Vec<String>,
    /// Replaces the assignees; empty clears them.
    pub assignee: Option<Vec<String>>,
    /// Sets the milestone; empty removes it.
    pub milestone: Option<String>,
    /// Replaces the blockers (LINK-003); empty clears them.
    pub dependencies: Option<Vec<String>>,
    pub plan: Option<String>,
    /// Replaces the implementation notes.
    pub notes: Option<String>,
    /// Added to the notes after what is there (CLI-002).
    pub append_notes: Vec<String>,
    pub final_summary: Option<String>,
    /// Acceptance criteria to add.
    pub add_ac: Vec<String>,
    pub check_ac: Vec<u32>,
    pub uncheck_ac: Vec<u32>,
    /// Position on the board (Backlog.md's `ordinal`).
    pub ordinal: Option<i64>,
}

/// A new ticket of `sys` with the next ID: its ID, path and text. The
/// title comes from `edit.title` and is required. Nothing is written.
pub fn create(
    ws: &Workspace,
    sys: &SystemDecl,
    edit: &TicketEdit,
) -> Result<(String, PathBuf, String), String> {
    let cfg = ws.backlog_config(sys).map_err(|e| e.to_string())?;
    let title = edit.title.as_deref().map(str::trim).unwrap_or_default();
    if title.is_empty() {
        return Err("the title is empty".into());
    }
    let id = ws.next_ticket_id(&sys.name, &cfg.task_prefix);
    let now = Value::Str(now_utc());
    let mut doc = TicketDoc::parse("---\n---\n");
    let fm = doc.frontmatter_mut().expect("frontmatter was just written");
    fm.set("id", &Value::Str(id.clone()));
    fm.set("title", &Value::Str(title.to_string()));
    fm.set("status", &Value::Str(cfg.default_status.clone()));
    fm.set("assignee", &Value::List(vec![]));
    fm.set("created_date", &now);
    fm.set("updated_date", &now);
    fm.set("labels", &Value::List(vec![]));
    fm.set("dependencies", &Value::List(vec![]));
    let edit = TicketEdit {
        title: None,
        ..edit.clone()
    };
    apply(&mut doc, &sys.name, &cfg, &edit)?;
    for item in &cfg.definition_of_done {
        doc.body_mut().add_item(Checklist::DefinitionOfDone, item);
    }
    let path = ws.tickets_dir(sys).join(ticket_file_name(&id, title));
    Ok((id, path, doc.render()))
}

/// `src`, a ticket of `sys`, with `edit` applied and `updated_date` set.
/// Fails, changing nothing, when any part of the edit cannot be made.
pub fn edit(
    ws: &Workspace,
    sys: &SystemDecl,
    src: &str,
    edit: &TicketEdit,
) -> Result<String, String> {
    let cfg = ws.backlog_config(sys).map_err(|e| e.to_string())?;
    let mut doc = TicketDoc::parse(src);
    apply(&mut doc, &sys.name, &cfg, edit)?;
    let fm = doc
        .frontmatter_mut()
        .expect("apply checked the frontmatter");
    fm.set("updated_date", &Value::Str(now_utc()));
    Ok(doc.render())
}

fn strings(v: &[String]) -> Value {
    Value::List(
        v.iter()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect(),
    )
}

fn apply(
    doc: &mut TicketDoc,
    system: &str,
    cfg: &BacklogConfig,
    e: &TicketEdit,
) -> Result<(), String> {
    let fm = doc.frontmatter_mut().ok_or("the file has no frontmatter")?;
    if let Some(t) = &e.title {
        if t.trim().is_empty() {
            return Err("the title is empty".into());
        }
        fm.set("title", &Value::Str(t.trim().to_string()));
    }
    if let Some(s) = &e.status {
        let st = cfg.status(s).ok_or_else(|| {
            format!(
                "unknown status `{s}`; statuses: {}",
                cfg.statuses.join(", ")
            )
        })?;
        fm.set("status", &Value::Str(st.to_string()));
    }
    if let Some(v) = &e.labels {
        fm.set("labels", &strings(v));
    }
    if !e.add_labels.is_empty() || !e.remove_labels.is_empty() {
        let mut labels = fm.get_list("labels").map_err(|e| e.to_string())?;
        for l in e.add_labels.iter().map(|l| l.trim()) {
            if !l.is_empty() && !labels.iter().any(|x| x == l) {
                labels.push(l.to_string());
            }
        }
        labels.retain(|x| !e.remove_labels.iter().any(|r| r.trim() == x));
        fm.set("labels", &Value::List(labels));
    }
    if let Some(v) = &e.assignee {
        fm.set("assignee", &strings(v));
    }
    match e.milestone.as_deref().map(str::trim) {
        Some("") => {
            fm.remove("milestone");
        }
        Some(m) => fm.set("milestone", &Value::Str(m.to_string())),
        None => {}
    }
    if let Some(v) = &e.dependencies {
        // ponytail: `worker:3` takes this system's ticket prefix; per-system prefixes if they ever differ.
        let refs: Vec<String> = v
            .iter()
            .map(|r| match r.split_once(':') {
                Some((s, id)) => format!("{}:{}", s.trim(), cfg.ticket_id(id)),
                None => cfg.ticket_id(r),
            })
            .collect();
        set_blockers(fm, system, &refs).map_err(|e| e.to_string())?;
    }
    if let Some(o) = e.ordinal {
        fm.set("ordinal", &Value::Int(o));
    }
    let body = doc.body_mut();
    for (text, section) in [
        (&e.description, Section::Description),
        (&e.plan, Section::Plan),
        (&e.notes, Section::Notes),
        (&e.final_summary, Section::FinalSummary),
    ] {
        if let Some(t) = text {
            body.set_section(section, t);
        }
    }
    for note in &e.append_notes {
        body.append_section(Section::Notes, note);
    }
    for ac in &e.add_ac {
        body.add_item(Checklist::AcceptanceCriteria, ac);
    }
    for (indexes, checked) in [(&e.check_ac, true), (&e.uncheck_ac, false)] {
        for &i in indexes {
            body.set_checked(Checklist::AcceptanceCriteria, i, checked)
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// Moves a ticket of `sys` into the archive (`archived`) or back to
/// `backlog/tasks` (CLI-007). The file moves with its content unchanged.
/// Returns the new path and the changes for `Workspace::write_all`.
pub fn archive(
    ws: &Workspace,
    sys: &SystemDecl,
    item: &Item,
    archived: bool,
) -> Result<(PathBuf, Vec<Change>), String> {
    if (item.location == Location::Archived) == archived {
        let state = if archived {
            "already archived"
        } else {
            "not archived"
        };
        return Err(format!("{} is {state}", item.id));
    }
    let tasks = ws.tickets_dir(sys);
    let dir = if archived {
        tasks.parent().map_or_else(
            || PathBuf::from("archive/tasks"),
            |b| b.join("archive").join("tasks"),
        )
    } else {
        tasks
    };
    let to = dir.join(item.path.file_name().ok_or("the ticket has no file name")?);
    let src = std::fs::read_to_string(ws.root.join(&item.path))
        .map_err(|e| format!("{}: {e}", item.path.display()))?;
    let changes = vec![
        Change {
            path: item.path.clone(),
            expected: Some(src.clone()),
            text: None,
        },
        Change {
            path: to.clone(),
            expected: None,
            text: Some(src),
        },
    ];
    Ok((to, changes))
}

/// Ordinals for a column after moving one ticket: `column` is the column's
/// tickets in board order with their ordinals, the moved one already at its
/// new place. The moved ticket takes the ordinal halfway between its
/// neighbours; when they leave no room, the whole column is respaced 1000,
/// 2000, ... Returns the tickets whose ordinal changes.
pub fn place(column: &[(usize, Option<i64>)], moved: usize) -> Vec<(usize, i64)> {
    let Some(at) = column.iter().position(|(t, _)| *t == moved) else {
        return Vec::new();
    };
    let before = at.checked_sub(1).and_then(|i| column[i].1);
    let after = column.get(at + 1).and_then(|c| c.1);
    let gap = match (before, after) {
        (None, None) if at == 0 && column.len() == 1 => Some(1000),
        (None, Some(a)) if at == 0 && a > 1 => Some(a / 2),
        (Some(b), None) if at + 1 == column.len() && column[..at].iter().all(|c| c.1.is_some()) => {
            Some(b + 1000)
        }
        (Some(b), Some(a)) if a - b > 1 && column.iter().all(|c| c.0 == moved || c.1.is_some()) => {
            Some(b + (a - b) / 2)
        }
        _ => None,
    };
    match gap {
        Some(o) => vec![(moved, o)],
        None => column
            .iter()
            .enumerate()
            .map(|(i, (t, _))| (*t, (i as i64 + 1) * 1000))
            .filter(|(t, o)| column.iter().find(|c| c.0 == *t).and_then(|c| c.1) != Some(*o))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::place;

    // WEB-002: ordinals between neighbours, respacing when there is no room.
    #[test]
    fn placing_in_a_column() {
        assert_eq!(place(&[(7, None)], 7), [(7, 1000)]);
        assert_eq!(
            place(&[(1, Some(1000)), (7, None), (2, Some(2000))], 7),
            [(7, 1500)]
        );
        assert_eq!(place(&[(7, Some(9)), (1, Some(1000))], 7), [(7, 500)]);
        assert_eq!(place(&[(1, Some(1000)), (7, None)], 7), [(7, 2000)]);
        assert_eq!(
            place(&[(1, Some(1000)), (7, None), (2, Some(1001))], 7),
            [(7, 2000), (2, 3000)],
            "no room: respaced"
        );
        assert_eq!(
            place(&[(1, None), (7, Some(5)), (2, None)], 7),
            [(1, 1000), (7, 2000), (2, 3000)],
            "neighbours without ordinals: respaced"
        );
    }
}
