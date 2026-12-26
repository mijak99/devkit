//! `devkit task`: show, list, create, edit and archive tickets.

use crate::common::{config, find, load, no_system, print_json, slash};
use crate::{CreateArgs, EditArgs, Fields, ListArgs, MoveArgs, Out, RULE, SCHEMA};
use devkit_core::item::TicketFields;
use devkit_core::tickets::{self, TicketEdit};
use devkit_core::workspace::Change;
use devkit_core::{Checklist, Item, Kind, Location, Section, SystemDecl, TicketDoc, Workspace};
use serde_json::{Value as Json, json};

/// A ticket's summary from its discovered fields, so listing reads no file.
pub(crate) fn summary(item: &Item) -> Json {
    let t = item.ticket.clone().unwrap_or_default();
    json!({
        "system": item.system,
        "id": item.id,
        "title": item.title,
        "status": t.status,
        "location": match item.location {
            Location::Active => "active",
            Location::Completed => "completed",
            Location::Archived => "archived",
        },
        "path": slash(&item.path),
        "labels": t.labels,
        "assignee": t.assignee,
        "milestone": t.milestone,
        "release": t.release,
        "dependencies": t.dependencies,
        "priority": t.priority,
        "created_date": t.created_date,
        "updated_date": t.updated_date,
        "ac_done": t.ac_done,
        "ac_total": t.ac_total,
    })
}

fn detail(item: &Item, doc: &TicketDoc) -> Json {
    let body = doc.body();
    let items = |c| {
        body.checklist(c)
            .iter()
            .map(|i| json!({"index": i.index, "checked": i.checked, "text": i.text}))
            .collect::<Vec<_>>()
    };
    let mut j = summary(item);
    let m = j.as_object_mut().expect("summary is an object");
    for (k, s) in [
        ("description", Section::Description),
        ("plan", Section::Plan),
        ("notes", Section::Notes),
        ("final_summary", Section::FinalSummary),
    ] {
        m.insert(k.into(), json!(body.section(s)));
    }
    m.insert(
        "acceptance_criteria".into(),
        json!(items(Checklist::AcceptanceCriteria)),
    );
    m.insert(
        "definition_of_done".into(),
        json!(items(Checklist::DefinitionOfDone)),
    );
    j
}

pub(crate) fn view(
    ws: &Workspace,
    scope: Option<&SystemDecl>,
    id: &str,
    out: &Out,
) -> Result<(), String> {
    let item = find(ws, scope, id, Some(Kind::Ticket))?;
    let (_, doc) = load(ws, item)?;
    let t = detail(item, &doc);
    if out.json {
        return print_json(&json!({"schema": SCHEMA, "kind": "task", "task": t}));
    }
    let str_of = |k: &str| t[k].as_str().unwrap_or_default().to_string();
    let list_of = |k: &str| {
        let v: Vec<_> = t[k]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Json::as_str)
            .collect();
        v.join(", ")
    };
    let mut s = format!(
        "File: {}\n\nTask {} - {}\n{}\n\n",
        str_of("path"),
        str_of("id"),
        str_of("title"),
        RULE.replace('-', "=")
    );
    for (label, value) in [
        ("System", str_of("system")),
        ("Status", str_of("status")),
        ("Priority", str_of("priority")),
        ("Assignee", list_of("assignee")),
        ("Labels", list_of("labels")),
        ("Milestone", str_of("milestone")),
        ("Release", str_of("release")),
        ("Dependencies", list_of("dependencies")),
        ("Created", str_of("created_date")),
        ("Updated", str_of("updated_date")),
    ] {
        if !value.is_empty() {
            s += &format!("{label}: {value}\n");
        }
    }
    let checklist = |k: &str| {
        let lines: Vec<_> = t[k]
            .as_array()
            .into_iter()
            .flatten()
            .map(|i| {
                let mark = if i["checked"] == true { "x" } else { " " };
                format!(
                    "- [{mark}] #{} {}",
                    i["index"],
                    i["text"].as_str().unwrap_or_default()
                )
            })
            .collect();
        lines.join("\n")
    };
    for (label, text) in [
        ("Description", str_of("description")),
        ("Acceptance Criteria", checklist("acceptance_criteria")),
        ("Definition of Done", checklist("definition_of_done")),
        ("Implementation Plan", str_of("plan")),
        ("Implementation Notes", str_of("notes")),
        ("Final Summary", str_of("final_summary")),
    ] {
        if !text.is_empty() {
            s += &format!("\n{label}:\n{RULE}\n{text}\n");
        }
    }
    print!("{s}");
    Ok(())
}

pub(crate) fn list(ws: &Workspace, scope: Option<&SystemDecl>, a: &ListArgs) -> Result<(), String> {
    let systems: Vec<&SystemDecl> =
        scope.map_or_else(|| ws.config.systems.iter().collect(), |s| vec![s]);
    let mut statuses: Vec<String> = Vec::new();
    let mut rows = Vec::new();
    for sys in &systems {
        let cfg = config(ws, sys)?;
        for st in cfg.statuses {
            if !statuses.contains(&st) {
                statuses.push(st);
            }
        }
        for item in ws.items_of(&sys.name) {
            if item.kind == Kind::Ticket && item.location == Location::Active {
                let t = item.ticket.as_ref().expect("tickets carry their fields");
                if keep(t, a) {
                    rows.push((item, t));
                }
            }
        }
    }
    rows.sort_by_key(|(i, _)| (&i.system, number(&i.id)));
    if a.out.json {
        let tasks: Vec<Json> = rows.iter().map(|(i, _)| summary(i)).collect();
        return print_json(&json!({"schema": SCHEMA, "kind": "task-list", "tasks": tasks}));
    }
    for (_, t) in &rows {
        if let Some(st) = &t.status
            && !statuses.contains(st)
        {
            statuses.push(st.clone());
        }
    }
    let qualify = systems.len() > 1;
    let mut groups = Vec::new();
    for st in &statuses {
        let mut s = format!("{st}:\n");
        let mut any = false;
        for (i, t) in rows.iter().filter(|(_, t)| t.status.as_ref() == Some(st)) {
            any = true;
            if let Some(p) = &t.priority {
                s += &format!("  [{}] ", p.to_uppercase());
            } else {
                s += "  ";
            }
            if qualify {
                s += &format!("{}:", i.system);
            }
            s += &format!("{} - {}", i.id, i.title);
            if t.ac_total > 0 {
                s += &format!(" (ac: {}/{})", t.ac_done, t.ac_total);
            }
            s.push('\n');
        }
        if any {
            groups.push(s);
        }
    }
    print!("{}", groups.join("\n"));
    Ok(())
}

fn keep(t: &TicketFields, a: &ListArgs) -> bool {
    let eq = |x: &str, y: &str| {
        x.trim_start_matches('@')
            .eq_ignore_ascii_case(y.trim().trim_start_matches('@'))
    };
    let has = |l: &[String], v: &str| l.iter().any(|x| eq(x, v));
    (a.status.is_empty()
        || a.status
            .iter()
            .any(|s| t.status.as_deref().is_some_and(|x| eq(x, s))))
        && a.labels.iter().all(|l| has(&t.labels, l))
        && a.milestone
            .as_deref()
            .is_none_or(|m| t.milestone.as_deref().is_some_and(|x| eq(x, m)))
        && a.assignee.as_deref().is_none_or(|p| has(&t.assignee, p))
}

/// The number after the last `-`, for ordering `TASK-2` before `TASK-10`.
fn number(id: &str) -> u64 {
    id.rsplit('-')
        .next()
        .and_then(|n| n.parse().ok())
        .unwrap_or(u64::MAX)
}

// ---- writing ----

impl Fields {
    /// The flags as a core ticket edit.
    fn edit(&self) -> TicketEdit {
        TicketEdit {
            description: self.description.clone(),
            status: self.status.clone(),
            labels: self.labels.clone(),
            assignee: self.assignee.clone(),
            milestone: self.milestone.clone(),
            release: self.release.clone(),
            priority: self.priority.clone(),
            dependencies: self.deps.clone(),
            plan: self.plan.clone(),
            notes: self.notes.clone(),
            final_summary: self.final_summary.clone(),
            add_ac: self.ac.clone(),
            add_dod: self.dod.clone(),
            ..TicketEdit::default()
        }
    }
}

pub(crate) fn create(ws: &Workspace, sys: &SystemDecl, a: &CreateArgs) -> Result<(), String> {
    let edit = TicketEdit {
        title: Some(a.title.clone()),
        ..a.fields.edit()
    };
    let (id, path, text) =
        tickets::create(ws, sys, &edit).map_err(|e| format!("{e}; nothing written"))?;
    let change = Change {
        path: path.clone(),
        expected: None,
        text: Some(text),
    };
    let saved = tickets::save(ws, sys, &[change], &format!("create {id}"), &id)
        .map_err(|e| format!("creating {id}: {e}; nothing written"))?;
    println!("Created {id} ({})", slash(&path));
    report(&saved);
    Ok(())
}

/// CLI-010: says what `tickets::save` committed; a refused commit is a
/// warning, not an error, because the files are written.
pub(crate) fn report(saved: &tickets::Saved) {
    if let Some(subject) = &saved.committed {
        println!("Committed: {subject}");
    }
    if let Some(warning) = &saved.warning {
        eprintln!("warning: {warning}");
    }
}

/// CLI-007
pub(crate) fn archive(
    ws: &Workspace,
    scope: Option<&SystemDecl>,
    id: &str,
    archived: bool,
) -> Result<(), String> {
    if scope.is_none() && !id.contains(':') {
        return Err(no_system(ws));
    }
    let item = find(ws, scope, id, Some(Kind::Ticket))?;
    let sys = ws
        .system(&item.system)
        .expect("items belong to declared systems");
    let ctx = |e: String| format!("{} ({}): {e}; nothing written", item.id, slash(&item.path));
    let (to, changes) = tickets::archive(ws, sys, item, archived).map_err(ctx)?;
    let what = format!(
        "{} {}",
        if archived { "archive" } else { "unarchive" },
        item.id
    );
    let saved =
        tickets::save(ws, sys, &changes, &what, &item.id).map_err(|e| ctx(e.to_string()))?;
    let verb = if archived { "Archived" } else { "Unarchived" };
    println!("{verb} {} ({})", item.id, slash(&to));
    report(&saved);
    Ok(())
}

/// CLI-014
pub(crate) fn move_ticket(
    ws: &Workspace,
    scope: Option<&SystemDecl>,
    a: &MoveArgs,
) -> Result<(), String> {
    if scope.is_none() && !a.id.contains(':') {
        return Err(no_system(ws));
    }
    let item = find(ws, scope, &a.id, Some(Kind::Ticket))?;
    let sys = ws
        .system(&item.system)
        .expect("items belong to declared systems");
    let (side, reference) = match (&a.before, &a.after) {
        (Some(r), _) => ("before", r),
        (_, Some(r)) => ("after", r),
        _ => unreachable!("one of them is required"),
    };
    let other = find(ws, Some(sys), reference, Some(Kind::Ticket))?;
    // Compared as core compares them: it puts a ticket beside one it does not
    // find in the column last.
    let status_of = |i: &Item| {
        let status = i.ticket.as_ref().and_then(|t| t.status.clone());
        status.unwrap_or_default()
    };
    if std::ptr::eq(item, other) {
        return Err(format!("{} cannot be placed beside itself", item.id));
    }
    if other.system != item.system
        || other.location != item.location
        || !status_of(other).eq_ignore_ascii_case(&status_of(item))
    {
        return Err(format!(
            "{reference} is not in the column of {}; nothing written",
            item.id
        ));
    }
    let status = item.ticket.as_ref().and_then(|t| t.status.as_deref());
    let status = status.ok_or_else(|| format!("{} has no status", item.id))?;
    let id = Some(other.id.as_str());
    let (before, after) = if side == "before" {
        (id, None)
    } else {
        (None, id)
    };
    let (_, changes) = tickets::move_ticket(ws, sys, item, status, after, before)
        .map_err(|e| format!("{}: {e}; nothing written", item.id))?;
    if changes.is_empty() {
        println!("{} is already {side} {}", item.id, other.id);
        return Ok(());
    }
    let what = format!("update {}", item.id);
    let saved = tickets::save(ws, sys, &changes, &what, &item.id)
        .map_err(|e| format!("{}: {e}; nothing written", item.id))?;
    println!("Moved {} {side} {}", item.id, other.id);
    report(&saved);
    Ok(())
}

pub(crate) fn edit(ws: &Workspace, scope: Option<&SystemDecl>, a: &EditArgs) -> Result<(), String> {
    if scope.is_none() && !a.id.contains(':') {
        return Err(no_system(ws));
    }
    let item = find(ws, scope, &a.id, Some(Kind::Ticket))?;
    let sys = ws
        .system(&item.system)
        .expect("items belong to declared systems");
    let ctx = |e: String| format!("{} ({}): {e}; nothing written", item.id, slash(&item.path));
    let (src, _) = load(ws, item)?;
    let edit = TicketEdit {
        title: a.title.clone(),
        add_labels: a.add_label.clone(),
        remove_labels: a.remove_label.clone(),
        append_notes: a.append_notes.clone(),
        check_ac: a.check_ac.clone(),
        uncheck_ac: a.uncheck_ac.clone(),
        remove_ac: a.remove_ac.clone(),
        check_dod: a.check_dod.clone(),
        uncheck_dod: a.uncheck_dod.clone(),
        remove_dod: a.remove_dod.clone(),
        ..a.fields.edit()
    };
    let text = tickets::edit(ws, sys, &src, &edit).map_err(ctx)?;
    let change = Change {
        path: item.path.clone(),
        expected: Some(src),
        text: Some(text),
    };
    let what = format!("update {}", item.id);
    let saved =
        tickets::save(ws, sys, &[change], &what, &item.id).map_err(|e| ctx(e.to_string()))?;
    println!("Updated {} ({})", item.id, slash(&item.path));
    report(&saved);
    Ok(())
}
