//! The planning view: tickets by milestone or planned release (TUI-015).

use super::{App, Choice, Effect, Field, Modal, NONE, Prompt, Shown, Tab, Then};
use devkit_core::plans::{self, PlanChange, PlanEdit};
use devkit_core::settings::{self, SaveError};
use devkit_core::tickets::Saved;
use ratatui::crossterm::event::{KeyCode, KeyEvent};

impl App {
    /// The keys planning has of its own; None for the board's.
    pub(super) fn planning_key(&mut self, k: KeyEvent) -> Option<Effect> {
        let KeyCode::Char(c) = k.code else {
            if k.code == KeyCode::Esc {
                self.go(Tab::Board);
                return Some(Effect::None);
            }
            return None;
        };
        match (c, self.by_release) {
            ('o', _) => {
                self.by_release = !self.by_release;
                self.rebuild();
            }
            ('c', false) => self.prompt("New milestone title", String::new(), Then::Milestone),
            ('c', true) => self.ask_plan(),
            ('C' | 'U' | 'e', false) => {
                let column = self.cols.get(self.col);
                let Some(id) = column.and_then(|c| c.id.clone()) else {
                    self.notice("choose a milestone's column", false);
                    return Some(Effect::None);
                };
                match c {
                    'C' => self.ask_milestone(id, true),
                    'U' => {
                        let next = plans::next_version(&self.ws, &self.system);
                        self.prompt(
                            &format!("Version of the release planned from {id}"),
                            next.unwrap_or_default(),
                            Then::Promote(id),
                        );
                    }
                    _ => self.ask_milestone(id, false),
                }
            }
            ('e', true) => match self.cols.get(self.col).and_then(|c| c.id.clone()) {
                Some(version) => {
                    self.go(Tab::Releases);
                    self.open_release(Shown::Planned(version));
                }
                None => self.notice("choose a planned release's column", false),
            },
            // By release there is nothing to close or promote.
            ('C' | 'U', true) => {}
            _ => return None,
        }
        Some(Effect::None)
    }

    /// Asks to close milestone `id`, or for its title. It is read again first,
    /// so that the question is about what its file holds.
    pub(super) fn ask_milestone(&mut self, id: String, close: bool) {
        let system = self.system.clone();
        self.reload();
        if self.system != system {
            return;
        }
        let found = settings::active_milestones(&self.ws, &self.system);
        let Some(m) = found.into_iter().find(|m| m.id == id) else {
            return self.notice(format!("{id} is gone"), true);
        };
        let title = m.title.clone();
        match std::fs::read_to_string(self.root.join(&m.path)) {
            Ok(text) if close => self.confirm(
                format!("Close {id} {title}? Its tickets keep their milestone value"),
                Then::CloseMilestone(id, text),
            ),
            Ok(text) => self.prompt("Milestone title", title, Then::Retitle(id, text)),
            Err(e) => self.notice(format!("{id}: {e}"), true),
        }
    }

    /// Asks for the version of a release to plan, with the next one filled in.
    pub(super) fn ask_plan(&mut self) {
        let next = plans::next_version(&self.ws, &self.system).unwrap_or_default();
        self.prompt("Version of the new release", next, Then::PlanVersion);
    }

    pub(super) fn prompt(&mut self, label: &str, text: String, then: Then) {
        self.modal = Some(Modal::Prompt(Prompt::new(label, text, then)));
    }

    /// Asks a yes/no question, opened on No; `then` runs on Yes.
    pub(super) fn confirm(&mut self, label: String, then: Then) {
        self.modal = Some(Modal::Choice(Choice {
            label,
            body: Vec::new(),
            scroll: 0,
            top: Default::default(),
            options: vec!["No".into(), "Yes".into()],
            at: 0,
            then,
        }));
    }

    /// Puts ticket `n` in column `to`: sets its milestone or release alone.
    pub(super) fn assign(&mut self, n: usize, to: usize) {
        let Some(key) = self.cols.get(to).map(|c| c.key.clone()) else {
            return;
        };
        let item = &self.ws.items[n];
        let id = item.id.clone();
        let base = match std::fs::read_to_string(self.root.join(&item.path)) {
            Ok(s) => s,
            Err(e) => {
                let why = format!("{}: {e}", item.path.display());
                return self.notice(why, true);
            }
        };
        if self.by_release {
            let key = if key.is_empty() { NONE } else { &key };
            self.edit_field(&id, Field::Release, key, &base);
        } else {
            self.edit_field(&id, Field::Milestone, &key, &base);
        }
    }

    /// Runs what a finished prompt of planning asked for.
    pub(super) fn planned(&mut self, then: Then, text: &str) {
        let text = text.trim();
        let Some(sys) = self.ws.system(&self.system) else {
            return;
        };
        match then {
            Then::Milestone => match settings::add_milestone(&self.ws, sys, text) {
                Ok((id, saved)) => self.saved(saved, format!("created {id}")),
                Err(e) => self.not_saved(e),
            },
            Then::CloseMilestone(id, before) => {
                let done = settings::close_milestone(&self.ws, sys, &id, Some(&before));
                self.wrote(done, format!("{id}: closed"));
            }
            Then::Retitle(id, before) => {
                let done = settings::rename_milestone(&self.ws, sys, &id, &before, text);
                self.wrote(done, format!("{id}: saved"));
            }
            Then::Promote(id) => {
                let change = plans::promote(&self.ws, &self.system, &id, text);
                if self.save_plan(change, format!("{id}: planned as {text}")) {
                    self.by_release = true;
                    self.rebuild();
                }
            }
            Then::PlanVersion => {
                // Refused before the goal is asked for.
                let edit = PlanEdit::default();
                match self.new_plan(text, &edit) {
                    Ok(_) => self.prompt(
                        "Goal (optional)",
                        String::new(),
                        Then::PlanGoal(text.to_string()),
                    ),
                    Err(e) => self.notice(e, true),
                }
            }
            Then::PlanGoal(version) => {
                let edit = PlanEdit {
                    title: Some(text.to_string()),
                    ..PlanEdit::default()
                };
                let change = self.new_plan(&version, &edit);
                self.save_plan(change, format!("planned {version}"));
            }
            Then::Goal(plan) => {
                let title = Some(text.to_string());
                let edit = PlanEdit {
                    title,
                    ..PlanEdit::default()
                };
                self.edit_plan(&plan, edit);
            }
            Then::Rename(plan) if plan.version == text => {}
            Then::Rename(plan) => {
                let rename = Some(text.to_string());
                let edit = PlanEdit {
                    rename,
                    ..PlanEdit::default()
                };
                self.edit_plan(&plan, edit);
            }
            Then::ReleaseVersion => self.write_notes(text),
            Then::Make(make) => self.queue_make(make),
            Then::Setting(change) => self.save_setting(*change, text),
            _ => {}
        }
    }

    /// The change that plans `version`; a plan that exists is refused, not edited.
    fn new_plan(&self, version: &str, edit: &PlanEdit) -> Result<PlanChange, String> {
        if plans::plan(&self.ws, &self.system, version)?.is_some_and(|p| !p.tagged) {
            return Err(format!("release `{version}` is planned already"));
        }
        plans::edit(&self.ws, &self.system, version, edit)
    }

    /// Writes a plan change; true when it was written.
    pub(super) fn save_plan(&mut self, change: Result<PlanChange, String>, done: String) -> bool {
        let saved = change
            .map_err(SaveError::from)
            .and_then(|c| Ok(plans::save(&self.ws, &self.system, &c)?));
        self.wrote(saved, done)
    }

    /// Reloads and says `done`, or why it was refused; true when it was written.
    pub(super) fn wrote(&mut self, saved: Result<Saved, SaveError>, done: String) -> bool {
        match saved {
            Ok(s) => {
                self.saved(s, done);
                true
            }
            Err(e) => {
                self.not_saved(e);
                false
            }
        }
    }

    fn not_saved(&mut self, e: SaveError) {
        self.refused = matches!(e, SaveError::Refused(_));
        self.reload();
        self.notice(e.to_string(), true);
    }
}
