//! What the keys do: moving, editing and creating tickets, and handling failed writes.

use super::{
    App, Choice, EditRequest, Edited, Effect, FILTERS, Field, Modal, NONE, Prompt, Tab, Then, View,
    check_items, list,
};
use devkit_core::item::{Kind, Location};
use devkit_core::plans::PlanEdit;
use devkit_core::releases;
use devkit_core::tickets::{self, TicketEdit};
use devkit_core::workspace::Change;
use devkit_core::{Checklist, Error, Section, TicketDoc};
use std::path::Path;

impl App {
    pub(super) fn write_failed(&mut self, e: Error) {
        if matches!(e, Error::Changed(_)) {
            self.notice("the ticket changed on disk; the board is reloaded", true);
        } else {
            self.notice(e.to_string(), true);
        }
        self.reload();
    }

    // ---- moving (TUI-003) ----

    pub(super) fn move_column(&mut self, d: isize) {
        let (Some(n), Some(to)) = (self.current_board(), self.col.checked_add_signed(d)) else {
            return;
        };
        if self.tab == Tab::Planning {
            return self.assign(n, to);
        }
        let Some(status) = self.cols.get(to).map(|c| c.key.clone()) else {
            return;
        };
        self.do_move(n, &status, None, None);
    }

    /// Places the ticket relative to the card shown above or below it.
    pub(super) fn reorder(&mut self, d: isize) {
        // The order within a milestone or release is not stored.
        if self.tab == Tab::Planning {
            return;
        }
        let Some(col) = self.cols.get(self.col) else {
            return;
        };
        let Some(n) = self.current_board() else {
            return;
        };
        // Completed and archived tickets have an order of their own (TUI-012).
        let place = self.ws.items[n].location;
        let alike = |c: &&usize| self.ws.items[**c].location == place;
        let next = if d < 0 {
            col.cards[..self.row].iter().rev().find(alike)
        } else {
            col.cards[self.row + 1..].iter().find(alike)
        };
        let Some(&other) = next else {
            return;
        };
        let (status, other) = (col.key.clone(), self.ws.items[other].id.clone());
        if d < 0 {
            self.do_move(n, &status, None, Some(&other));
        } else {
            self.do_move(n, &status, Some(&other), None);
        }
    }

    pub(super) fn do_move(
        &mut self,
        n: usize,
        status: &str,
        after: Option<&str>,
        before: Option<&str>,
    ) {
        let item = &self.ws.items[n];
        let id = item.id.clone();
        let Some(sys) = self.ws.system(&item.system) else {
            return;
        };
        match tickets::move_ticket(&self.ws, sys, item, status, after, before) {
            Err(e) => self.notice(e.to_string(), true),
            Ok((_, changes)) if changes.is_empty() => {}
            Ok((status, changes)) => {
                match tickets::save(&self.ws, sys, &changes, &format!("update {id}"), &id) {
                    Err(e) => self.write_failed(e),
                    Ok(saved) => {
                        self.sel = Some(id.clone());
                        self.saved(saved, format!("{id}: {status}"));
                    }
                }
            }
        }
    }

    /// After a write: reloads and says what was done, whether the engine
    /// committed it (CLI-010, TUI-010) and, if git refused, why not, as an
    /// error. The files are written either way.
    pub(super) fn saved(&mut self, saved: tickets::Saved, done: String) {
        self.reload();
        match (saved.committed, saved.warning) {
            (_, Some(w)) => self.notice(format!("{done}; {w}"), true),
            (Some(_), None) => self.notice(format!("{done} (committed)"), false),
            (None, None) => self.notice(done, false),
        }
    }

    // ---- archiving (TUI-012) ----

    /// Archives ticket `n`, or brings it back when it is archived.
    pub(super) fn archive(&mut self, n: usize) {
        let item = &self.ws.items[n];
        let (id, on) = (item.id.clone(), item.location != Location::Archived);
        let Some(sys) = self.ws.system(&item.system) else {
            return;
        };
        let changes = match tickets::archive(&self.ws, sys, item, on) {
            Ok((_, changes)) => changes,
            Err(e) => return self.notice(e, true),
        };
        let verb = if on { "archive" } else { "unarchive" };
        match tickets::save(&self.ws, sys, &changes, &format!("{verb} {id}"), &id) {
            Ok(saved) => {
                let hint = if on && !self.all {
                    "; v on the board shows it"
                } else {
                    ""
                };
                self.saved(saved, format!("{id}: {verb}d{hint}"));
            }
            Err(e) => self.write_failed(e),
        }
    }

    // ---- editing and creating (TUI-005) ----

    pub(super) fn edit_section(&mut self, n: usize, section: Section) -> Effect {
        let item = &self.ws.items[n];
        let path = item.path.clone();
        match std::fs::read_to_string(self.root.join(&path)) {
            Ok(base) => Effect::Edit(EditRequest {
                id: item.id.clone(),
                text: TicketDoc::parse(&base)
                    .body()
                    .section(section)
                    .unwrap_or_default(),
                what: Edited::Section {
                    section,
                    path,
                    base,
                },
            }),
            Err(e) => {
                self.notice(format!("{}: {e}", path.display()), true);
                Effect::None
            }
        }
    }

    /// Writes the text the editor returned. True when `tmp`, which
    /// holds the text, must stay because the write was refused (TUI-007).
    pub fn finish_edit(&mut self, req: EditRequest, edited: &str, tmp: &Path) -> bool {
        let edited = edited.trim();
        if let Edited::ReleaseNotes { offered } = req.what {
            self.ask_make(req.id, offered, edited);
            return false;
        }
        if edited == req.text.trim() {
            return false;
        }
        let kept = format!("; your text is kept in {}", tmp.display());
        let (section, path, base) = match req.what {
            Edited::Section {
                section,
                path,
                base,
            } => (section, path, base),
            Edited::PlanNotes(plan) => {
                let edit = PlanEdit {
                    notes: Some(edited.to_string()),
                    ..PlanEdit::default()
                };
                let written = self.edit_plan(&plan, edit);
                if !written && let Some(m) = &mut self.message {
                    m.text += &kept;
                }
                return !written;
            }
            Edited::ReleaseNotes { .. } => return false,
        };
        let Some(n) = self.find(&req.id) else {
            self.notice(format!("{} is gone{kept}", req.id), true);
            return true;
        };
        let Some(sys) = self.ws.system(&self.ws.items[n].system) else {
            return true;
        };
        let mut edit = TicketEdit::default();
        let (field, name) = match section {
            Section::Description => (&mut edit.description, "description"),
            Section::Plan => (&mut edit.plan, "plan"),
            Section::Notes => (&mut edit.notes, "notes"),
            Section::FinalSummary => (&mut edit.final_summary, "final summary"),
        };
        *field = Some(edited.to_string());
        let text = match tickets::edit(&self.ws, sys, &base, &edit) {
            Ok(t) => t,
            Err(e) => {
                self.notice(format!("{e}{kept}"), true);
                return true;
            }
        };
        let change = Change {
            path,
            expected: Some(base),
            text: Some(text),
        };
        match tickets::save(
            &self.ws,
            sys,
            &[change],
            &format!("update {}", req.id),
            &req.id,
        ) {
            Ok(saved) => {
                self.saved(saved, format!("{}: {name} saved", req.id));
                false
            }
            Err(e) => {
                let why = if matches!(e, Error::Changed(_)) {
                    "the ticket changed on disk".to_string()
                } else {
                    e.to_string()
                };
                self.reload();
                self.notice(format!("{why}{kept}"), true);
                true
            }
        }
    }

    pub(super) fn submit_prompt(&mut self, p: Prompt) {
        match p.then {
            Then::Search { .. } => {}
            Then::Create => self.create(p.text),
            Then::Find if p.text.trim().is_empty() => {}
            Then::Find => {
                self.find_all(p.text, 0);
                self.view = View::Results;
            }
            Then::Field(id, f, base) => {
                self.edit_field(&id, f, &p.text, &base);
            }
            Then::Since => {
                self.check.since = p.text.trim().to_string();
                self.refresh_view();
            }
            then => {
                // In the settings a refused text can be corrected.
                let again = Prompt::new(&p.label, p.text.clone(), then.clone());
                let system = self.system.clone();
                self.refused = false;
                self.planned(then, &p.text);
                if self.tab == Tab::Settings && self.refused && self.system == system {
                    self.modal = Some(Modal::Prompt(again));
                }
            }
        }
    }

    pub(super) fn submit_choice(&mut self, c: Choice) {
        // Its options are files to tick; there may be none.
        if let Then::Renumber(r) = c.then {
            return self.renumber(*r);
        }
        let picked = c.options[c.at].clone();
        match c.then {
            Then::Field(id, f @ (Field::RemoveItem | Field::TickItem), base) => {
                let tick = matches!(f, Field::TickItem);
                // The list stays open for the next tick, unless this one was refused.
                // It is this ticket's list, also when the board no longer shows the ticket.
                if self.edit_field(&id, f, &c.at.to_string(), &base)
                    && tick
                    && let Some(n) = self.find(&id)
                {
                    self.ask(n, Field::TickItem);
                    if let Some(Modal::Choice(next)) = &mut self.modal {
                        next.at = c.at.min(next.options.len() - 1);
                    }
                }
            }
            Then::Field(id, f, base) => {
                self.edit_field(&id, f, &picked, &base);
            }
            Then::FilterKey => {
                let key = FILTERS[c.at];
                let mut values: Vec<String> = Vec::new();
                let tickets = self.ws.items.iter().filter(|i| {
                    i.kind == Kind::Ticket && i.system == self.system && self.shows(i.location)
                });
                for it in tickets {
                    let t = it.ticket.clone().unwrap_or_default();
                    let have: Vec<String> = match key {
                        "label" => t.labels,
                        "assignee" => t.assignee,
                        "milestone" => t.milestone.into_iter().collect(),
                        "release" => t.release.into_iter().collect(),
                        _ => t.priority.into_iter().collect(),
                    };
                    for v in have {
                        if !values.iter().any(|x| x.eq_ignore_ascii_case(&v)) {
                            values.push(v);
                        }
                    }
                }
                if key == "release" {
                    values.sort_by(|a, b| releases::compare(b, a));
                } else {
                    values.sort();
                }
                values.insert(0, "Any".into());
                self.modal = Some(Modal::Choice(Choice {
                    body: Vec::new(),
                    scroll: 0,
                    top: Default::default(),
                    label: format!("Filter {key}"),
                    options: values,
                    at: 0,
                    then: Then::FilterValue(key),
                }));
            }
            Then::FilterValue(key) => {
                self.filters.retain(|(k, _)| *k != key);
                if c.at > 0 {
                    self.filters.push((key, picked));
                }
                self.rebuild();
            }
            Then::MatrixKind { from } => {
                let kind = if from {
                    &mut self.check.from
                } else {
                    &mut self.check.to
                };
                *kind = Kind::from_name(&picked).unwrap_or(*kind);
                self.refresh_view();
            }
            Then::Setting(change) => self.chose_setting(*change, c.at),
            Then::Seen => {}
            then if c.at > 0 => self.planned(then, ""),
            _ => {}
        }
    }

    /// Edits one field of the file as it was when the prompt opened; a file
    /// that has changed since is refused (TUI-007). `text` is the value, or
    /// the position of the item to tick or remove. Whether it was saved.
    pub(super) fn edit_field(&mut self, id: &str, f: Field, text: &str, base: &str) -> bool {
        let mut edit = TicketEdit::default();
        match f {
            Field::Title => edit.title = Some(text.to_string()),
            Field::Status => edit.status = Some(text.to_string()),
            Field::Priority => {
                edit.priority = Some(if text == NONE {
                    String::new()
                } else {
                    text.to_string()
                })
            }
            Field::Labels => edit.labels = Some(list(text)),
            Field::Assignees => edit.assignee = Some(list(text)),
            Field::Milestone => edit.milestone = Some(text.trim().to_string()),
            Field::Blockers => edit.dependencies = Some(list(text)),
            Field::Release => {
                edit.release = Some(if text == NONE {
                    String::new()
                } else {
                    text.to_string()
                })
            }
            Field::AddItem(list) => {
                let item = text.trim().to_string();
                if item.is_empty() {
                    self.notice("the item is empty", true);
                    return false;
                }
                match list {
                    Checklist::AcceptanceCriteria => edit.add_ac.push(item),
                    Checklist::DefinitionOfDone => edit.add_dod.push(item),
                }
            }
            Field::RemoveItem | Field::TickItem => {
                let items = check_items(&TicketDoc::parse(base));
                let Some((list, i)) = text.parse().ok().and_then(|at: usize| items.get(at)) else {
                    return false;
                };
                let e = &mut edit;
                let numbers = match (list, f, i.checked) {
                    (Checklist::AcceptanceCriteria, Field::RemoveItem, _) => &mut e.remove_ac,
                    (Checklist::AcceptanceCriteria, _, false) => &mut e.check_ac,
                    (Checklist::AcceptanceCriteria, _, true) => &mut e.uncheck_ac,
                    (Checklist::DefinitionOfDone, Field::RemoveItem, _) => &mut e.remove_dod,
                    (Checklist::DefinitionOfDone, _, false) => &mut e.check_dod,
                    (Checklist::DefinitionOfDone, _, true) => &mut e.uncheck_dod,
                };
                numbers.push(i.index);
            }
        }
        let Some(item) = self.find(id).map(|n| &self.ws.items[n]) else {
            self.notice(format!("{id} is gone"), true);
            return false;
        };
        let Some(sys) = self.ws.system(&item.system) else {
            return false;
        };
        let path = item.path.clone();
        let new = match tickets::edit(&self.ws, sys, base, &edit) {
            Ok(t) => t,
            Err(e) => {
                self.notice(e, true);
                return false;
            }
        };
        let change = Change {
            path,
            expected: Some(base.to_string()),
            text: Some(new),
        };
        match tickets::save(&self.ws, sys, &[change], &format!("update {id}"), id) {
            Ok(saved) => {
                self.sel = Some(id.to_string());
                self.saved(saved, format!("{id}: saved"));
                true
            }
            Err(e) => {
                self.write_failed(e);
                false
            }
        }
    }

    pub(super) fn create(&mut self, title: String) {
        let Some(sys) = self.ws.system(&self.system) else {
            return;
        };
        let edit = TicketEdit {
            title: Some(title),
            ..TicketEdit::default()
        };
        match tickets::create(&self.ws, sys, &edit) {
            Err(e) => self.notice(e, true),
            Ok((id, path, text)) => {
                let change = Change {
                    path,
                    expected: None,
                    text: Some(text),
                };
                match tickets::save(&self.ws, sys, &[change], &format!("create {id}"), &id) {
                    Ok(saved) => {
                        self.sel = Some(id.clone());
                        self.saved(saved, format!("created {id}"));
                    }
                    Err(e) => self.write_failed(e),
                }
            }
        }
    }
}
