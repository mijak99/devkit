//! Creating, editing and ordering tickets: the one implementation behind
//! the CLI's `task create`/`task edit` and the web UI (WEB-004).

use crate::backlog::{now_utc, ticket_file_name};
use crate::item::{Item, Kind, Location};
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
    /// Sets the planned release (ADR 0026), which must exist and not be tagged; empty removes it.
    pub release: Option<String>,
    /// Sets the priority (`high`, `medium` or `low`, any case); empty removes it.
    pub priority: Option<String>,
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
    /// Criteria to delete, numbered as before this edit (CLI-011).
    pub remove_ac: Vec<u32>,
    /// The same for the Definition of Done (CLI-015).
    pub add_dod: Vec<String>,
    pub check_dod: Vec<u32>,
    pub uncheck_dod: Vec<u32>,
    pub remove_dod: Vec<u32>,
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
    let id = ws.next_ticket_id(sys, &cfg.task_prefix)?;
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
    check_release(ws, sys, edit)?;
    let edit = TicketEdit {
        title: None,
        ..edit.clone()
    };
    for item in &cfg.definition_of_done {
        doc.body_mut().add_item(Checklist::DefinitionOfDone, item);
    }
    apply(&mut doc, &sys.name, &cfg, &edit)?;
    let path = ws.tickets_dir(sys).join(ticket_file_name(&id, title));
    Ok((id, path, doc.render()))
}

/// `src`, a ticket of `sys`, with `edit` applied and `updated_date` set,
/// unless the edit only places the ticket on the board (an ordinal alone).
/// Fails, changing nothing, when any part of the edit cannot be made.
pub fn edit(
    ws: &Workspace,
    sys: &SystemDecl,
    src: &str,
    edit: &TicketEdit,
) -> Result<String, String> {
    check_release(ws, sys, edit)?;
    edit_unchecked(ws, sys, src, edit)
}

/// A planned release a ticket is put in must exist and not be made yet (ADR 0026).
fn check_release(ws: &Workspace, sys: &SystemDecl, edit: &TicketEdit) -> Result<(), String> {
    let Some(v) = edit
        .release
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    else {
        return Ok(());
    };
    match crate::plans::plan(ws, &sys.name, v)? {
        None => Err(format!(
            "system `{}` has no planned release `{v}`; plan it with `release plan`",
            sys.name
        )),
        Some(p) if p.tagged => Err(format!("release `{v}` is made already; plan a new one")),
        Some(_) => Ok(()),
    }
}

/// `edit` without the check of the planned release, for the edits that
/// rename or release a plan.
pub(crate) fn edit_unchecked(
    ws: &Workspace,
    sys: &SystemDecl,
    src: &str,
    edit: &TicketEdit,
) -> Result<String, String> {
    let cfg = ws.backlog_config(sys).map_err(|e| e.to_string())?;
    let mut doc = TicketDoc::parse(src);
    apply(&mut doc, &sys.name, &cfg, edit)?;
    let placing = TicketEdit {
        ordinal: edit.ordinal,
        ..TicketEdit::default()
    };
    if *edit != placing {
        let fm = doc
            .frontmatter_mut()
            .expect("apply checked the frontmatter");
        fm.set("updated_date", &Value::Str(now_utc()));
    }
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
        // WEB-002: a ticket changing column takes its natural place there.
        let was = fm.get_str("status").ok().flatten();
        if e.ordinal.is_none() && !was.is_some_and(|w| w.trim().eq_ignore_ascii_case(st)) {
            fm.remove("ordinal");
        }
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
    match e.release.as_deref().map(str::trim) {
        Some("") => {
            fm.remove("release");
        }
        Some(r) => fm.set("release", &Value::Str(r.to_string())),
        None => {}
    }
    match e.priority.as_deref().map(|p| p.trim().to_lowercase()) {
        Some(p) if p.is_empty() => {
            fm.remove("priority");
        }
        Some(p) if ["high", "medium", "low"].contains(&p.as_str()) => {
            fm.set("priority", &Value::Str(p))
        }
        Some(p) => return Err(format!("unknown priority `{p}`; use high, medium or low")),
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
    for (list, check, uncheck, remove, add) in [
        (
            Checklist::AcceptanceCriteria,
            &e.check_ac,
            &e.uncheck_ac,
            &e.remove_ac,
            &e.add_ac,
        ),
        (
            Checklist::DefinitionOfDone,
            &e.check_dod,
            &e.uncheck_dod,
            &e.remove_dod,
            &e.add_dod,
        ),
    ] {
        for (indexes, checked) in [(check, true), (uncheck, false)] {
            for &i in indexes {
                body.set_checked(list, i, checked)
                    .map_err(|e| e.to_string())?;
            }
        }
        // Numbers in check, uncheck and remove mean the items as they were
        // before this edit, so the new ones are added last (CLI-011).
        body.remove_items(list, remove).map_err(|e| e.to_string())?;
        for text in add.iter().filter(|t| !t.trim().is_empty()) {
            body.add_item(list, text);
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

/// Board order within a column: ordinal, then priority, then ID number,
/// as Backlog.md orders its board.
pub fn order(item: &Item) -> (i64, u8, u64, String) {
    let t = item.ticket.clone().unwrap_or_default();
    let prio = match t.priority.as_deref().map(str::to_lowercase).as_deref() {
        Some("high") => 0,
        Some("medium") => 1,
        Some("low") => 2,
        _ => 3,
    };
    let n = item
        .id
        .rsplit('-')
        .next()
        .and_then(|n| n.parse().ok())
        .unwrap_or(u64::MAX);
    (t.ordinal.unwrap_or(i64::MAX), prio, n, item.id.clone())
}

/// What `save` did besides writing.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Saved {
    /// The subject of the commit made, when one was.
    pub committed: Option<String>,
    /// Why the files are not committed although the system's `auto_commit`
    /// is on, worded for the person: "written but not committed: ...". The
    /// files are written.
    pub warning: Option<String>,
}

/// The one way a ticket change reaches the files for a person, whichever UI
/// they use (CLI-010, TUI-010, WEB-018, ADR 0023): writes `changes` as one
/// operation, refused if a file differs from what the change was based on,
/// then commits exactly the files written when the system's `auto_commit` is
/// on. The commit has the subject `chore(backlog): <what>` and a
/// `Task: <id>` trailer; `bypass_git_hooks` skips git's hooks. Nothing is
/// committed outside a git repository or when nothing changed.
pub fn save(
    ws: &Workspace,
    sys: &SystemDecl,
    changes: &[Change],
    what: &str,
    id: &str,
) -> crate::Result<Saved> {
    save_many(ws, sys, changes, what, &[id.to_string()])
}

/// `save` for changes to several tickets: one commit with a `Task:` trailer for each (none
/// when `ids` is empty).
pub fn save_many(
    ws: &Workspace,
    sys: &SystemDecl,
    changes: &[Change],
    what: &str,
    ids: &[String],
) -> crate::Result<Saved> {
    if changes.is_empty() {
        return Ok(Saved::default());
    }
    ws.write_all(changes)?;
    let Ok(cfg) = ws.backlog_config(sys) else {
        return Ok(Saved::default());
    };
    if !cfg.auto_commit {
        return Ok(Saved::default());
    }
    let paths: Vec<String> = changes
        .iter()
        .map(|c| c.path.to_string_lossy().replace('\\', "/"))
        .collect();
    let subject = format!("chore(backlog): {what}");
    let trailers: Vec<String> = ids.iter().map(|id| format!("Task: {id}")).collect();
    let message = if trailers.is_empty() {
        subject.clone()
    } else {
        format!("{subject}\n\n{}", trailers.join("\n"))
    };
    Ok(
        match crate::git::commit_paths(&ws.root, &paths, &message, cfg.bypass_git_hooks) {
            Ok(made) => Saved {
                committed: made.then_some(subject),
                warning: None,
            },
            Err(e) => Saved {
                committed: None,
                warning: Some(format!("written but not committed: {e}")),
            },
        },
    )
}

/// Why a move did not happen: the request is not allowed, or the files
/// could not be read.
#[derive(Debug, thiserror::Error)]
pub enum MoveError {
    #[error("{0}")]
    Refused(String),
    #[error("{0}")]
    Failed(String),
}

/// WEB-002, TUI-003: moves a ticket of `sys` to the column `status` names.
/// To another column the status alone changes and core drops the ordinal, so
/// the ticket takes its natural place there. Within its column it is placed
/// after the ticket `after` names, else before the one `before` names, else
/// last, writing only the tickets whose ordinal must change; placed where it
/// already is, nothing is written. A ticket can be reordered in the column of
/// a status the configuration does not list, but not moved into one. Returns the status as configured and the
/// changes for `Workspace::write_all`, which refuses a file changed since it
/// was read here.
pub fn move_ticket(
    ws: &Workspace,
    sys: &SystemDecl,
    item: &Item,
    status: &str,
    after: Option<&str>,
    before: Option<&str>,
) -> Result<(String, Vec<Change>), MoveError> {
    let moved = ws
        .items
        .iter()
        .position(|i| std::ptr::eq(i, item))
        .expect("an item of the workspace");
    let cfg = ws
        .backlog_config(sys)
        .map_err(|e| MoveError::Failed(e.to_string()))?;
    let fields = |n: usize| ws.items[n].ticket.clone().unwrap_or_default();
    let same_column = fields(moved)
        .status
        .is_some_and(|s| s.eq_ignore_ascii_case(status));
    let status = match cfg.status(status) {
        Some(s) => s.to_string(),
        None if same_column => status.to_string(),
        None => {
            return Err(MoveError::Refused(format!(
                "unknown status `{status}`; statuses: {}",
                cfg.statuses.join(", ")
            )));
        }
    };
    let edits: Vec<(usize, TicketEdit)> = if !same_column {
        vec![(
            moved,
            TicketEdit {
                status: Some(status.clone()),
                ..TicketEdit::default()
            },
        )]
    } else {
        let in_column = |n: usize| {
            let i = &ws.items[n];
            n != moved
                && i.kind == Kind::Ticket
                && i.system == sys.name
                && i.location == item.location
                && fields(n)
                    .status
                    .is_some_and(|s| s.eq_ignore_ascii_case(&status))
        };
        let mut column: Vec<usize> = (0..ws.items.len()).filter(|n| in_column(*n)).collect();
        column.sort_by_key(|n| order(&ws.items[*n]));
        let pos_of = |id: &str| {
            column
                .iter()
                .position(|n| ws.items[*n].id.eq_ignore_ascii_case(id))
        };
        let at = match (after, before) {
            (Some(a), _) => pos_of(a).map(|p| p + 1),
            (None, Some(b)) => pos_of(b),
            (None, None) => None,
        }
        .unwrap_or(column.len());
        let mut was = column.clone();
        was.push(moved);
        was.sort_by_key(|n| order(&ws.items[*n]));
        column.insert(at, moved);
        let with_ordinals: Vec<(usize, Option<i64>)> = if column == was {
            Vec::new()
        } else {
            column.iter().map(|n| (*n, fields(*n).ordinal)).collect()
        };
        place(&with_ordinals, moved)
            .into_iter()
            .map(|(n, o)| {
                (
                    n,
                    TicketEdit {
                        ordinal: Some(o),
                        ..TicketEdit::default()
                    },
                )
            })
            .collect()
    };
    let mut changes = Vec::new();
    for (n, e) in &edits {
        let it = &ws.items[*n];
        let src = std::fs::read_to_string(ws.root.join(&it.path))
            .map_err(|e| MoveError::Failed(format!("{}: {e}", it.path.display())))?;
        let text =
            edit(ws, sys, &src, e).map_err(|e| MoveError::Refused(format!("{}: {e}", it.id)))?;
        changes.push(Change {
            path: it.path.clone(),
            expected: Some(src),
            text: Some(text),
        });
    }
    Ok((status, changes))
}

/// Ordinals after moving one ticket within its column (WEB-002). `column`
/// lists the column's tickets in board order with their ordinals, the moved
/// one at its new place; tickets without an ordinal sort after those with
/// one. The moved ticket gets an ordinal, and so does each ticket above it
/// that has none. When the neighbours leave no room, the window widens by
/// one ticket each way until it fits, and is spaced evenly; tickets outside
/// it keep theirs. Returns the tickets whose ordinal changes.
pub fn place(column: &[(usize, Option<i64>)], moved: usize) -> Vec<(usize, i64)> {
    let Some(k) = column.iter().position(|(t, _)| *t == moved) else {
        return Vec::new();
    };
    let ord = |i: usize| column[i].1.filter(|_| column[i].0 != moved);
    let mut a = (0..k)
        .rev()
        .take_while(|&i| ord(i).is_none())
        .last()
        .unwrap_or(k);
    let mut b = k;
    loop {
        // Above the window every ticket has an ordinal.
        let lo = a.checked_sub(1).and_then(ord).unwrap_or(0);
        let hi = column.get(b + 1).and_then(|_| ord(b + 1));
        let n = (b - a + 1) as i64;
        let step = match hi {
            None => Some(1000),
            Some(hi) if hi - lo > n => Some((hi - lo) / (n + 1)),
            Some(_) => None,
        };
        if let Some(step) = step {
            return (a..=b)
                .zip(1..)
                .map(|(i, j)| (i, lo + step * j))
                .filter(|(i, o)| column[*i].1 != Some(*o))
                .map(|(i, o)| (column[i].0, o))
                .collect();
        }
        b += 1;
        a = a.saturating_sub(1);
    }
}

#[cfg(test)]
mod tests {
    use super::place;

    // WEB-002: the moved ticket and the unordered tickets above it get
    // ordinals; no room widens the window, never the whole column.
    #[test]
    fn placing_in_a_column() {
        assert_eq!(place(&[(7, None)], 7), [(7, 1000)]);
        assert_eq!(
            place(&[(1, Some(1000)), (7, None), (2, Some(2000))], 7),
            [(7, 1500)]
        );
        assert_eq!(place(&[(7, Some(9)), (1, Some(1000))], 7), [(7, 500)]);
        assert_eq!(place(&[(1, Some(1000)), (7, Some(5))], 7), [(7, 2000)]);
        assert_eq!(
            place(&[(7, None), (1, None), (2, None)], 7),
            [(7, 1000)],
            "top of a column without ordinals: one ticket"
        );
        assert_eq!(
            place(&[(1, None), (2, None), (7, None), (3, None)], 7),
            [(1, 1000), (2, 2000), (7, 3000)],
            "the unordered tickets above get ordinals, those below none"
        );
        assert_eq!(
            place(&[(1, Some(1000)), (2, None), (7, None), (3, None)], 7),
            [(2, 2000), (7, 3000)]
        );
        assert_eq!(
            place(
                &[
                    (1, Some(1000)),
                    (7, None),
                    (2, Some(1001)),
                    (3, Some(1002)),
                    (4, Some(5000))
                ],
                7
            ),
            [(1, 250), (7, 500), (2, 750)],
            "no room: the nearest neighbours are respaced, not the column"
        );
    }
}
