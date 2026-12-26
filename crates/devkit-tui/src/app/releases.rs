//! The releases view: what is planned and made, and making a release (TUI-016).

use super::lines::{field, line};
use super::{App, EditRequest, Edited, Effect, Modal, Part, Tab, Then, View};
use crate::markdown::Ink;
use devkit_core::plans::{self, Plan, PlanEdit};
use devkit_core::releases::{self, Preview};
use ratatui::crossterm::event::{KeyCode, KeyEvent};

/// What a row of the list stands for, and what a page shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shown {
    Unreleased,
    Planned(String),
    Made(String),
    Composite(String),
}

/// The releases of a system as last read from git.
pub struct Releases {
    pub system: String,
    pub rows: Vec<(Shown, String)>,
    pub at: usize,
    /// Why there are only composite releases.
    pub why: Option<String>,
}

/// Work that waits for git, done after the screen says so.
pub(super) enum Work {
    List,
    Page,
    Make(Box<Make>),
    Check,
}

/// Notes a person wrote for a release that is not made yet.
pub(super) struct Draft {
    system: String,
    version: String,
    /// The notes the editor first opened with.
    offered: String,
    text: String,
}

/// A release a person confirmed.
#[derive(Clone)]
pub struct Make {
    pub version: String,
    pub notes: String,
    /// What the question said.
    pub preview: Preview,
}

impl App {
    /// Does what waits for git; true when there was something to do and the
    /// screen needs drawing again. The event loop calls it after drawing.
    pub fn work(&mut self) -> bool {
        let work = std::mem::take(&mut self.work);
        let any = !work.is_empty();
        for w in work {
            match w {
                Work::List => self.read_releases(),
                Work::Page => self.read_page(),
                Work::Make(m) => self.make(*m),
                Work::Check => self.read_check(),
            }
        }
        any
    }

    /// Whether something still waits for git.
    pub fn reading(&self) -> bool {
        !self.work.is_empty()
    }

    /// Adds `w` to what is done after this draw, once.
    pub(super) fn queue(&mut self, w: Work) {
        let kind = std::mem::discriminant(&w);
        self.work.retain(|o| std::mem::discriminant(o) != kind);
        self.work.push(w);
    }

    /// Reads the shown list, and the open page, again after this draw.
    pub(super) fn refresh_releases(&mut self) {
        if self.tab == Tab::Releases {
            self.queue(Work::List);
            if matches!(self.view, View::Release { .. }) {
                self.queue(Work::Page);
            }
        }
    }

    pub(super) fn open_release(&mut self, shown: Shown) {
        self.view = View::Release {
            shown,
            scroll: 0,
            lines: None,
            notice: Vec::new(),
        };
        self.queue(Work::Page);
    }

    fn read_releases(&mut self) {
        let (mut rows, mut why) = (Vec::new(), None);
        match self.system_releases() {
            Ok(r) => rows = r,
            Err(e) => why = Some(e),
        }
        match releases::composites(&self.ws, &self.system) {
            Ok(names) => rows.extend(names.into_iter().map(|n| {
                let text = format!("{n}  (composite)");
                (Shown::Composite(n), text)
            })),
            Err(e) => why = why.or(Some(e)),
        }
        // The selection stays on its release.
        let old = self.releases.take().filter(|r| r.system == self.system);
        let at = old.map_or(0, |o| {
            let chosen = o.rows.get(o.at).map(|r| &r.0);
            let found = rows.iter().position(|r| Some(&r.0) == chosen);
            found.unwrap_or(o.at.min(rows.len().saturating_sub(1)))
        });
        self.releases = Some(Releases {
            system: self.system.clone(),
            rows,
            at,
            why,
        });
    }

    fn system_releases(&self) -> Result<Vec<(Shown, String)>, String> {
        let (ws, system) = (&self.ws, &self.system);
        let unreleased = releases::release(ws, system, None)?;
        let next = match releases::suggest(ws, &unreleased) {
            Some(v) => format!("suggested {v}"),
            None => "no commits".into(),
        };
        let mut rows = vec![(Shown::Unreleased, format!("Unreleased  {next}"))];
        for p in plans::plans(ws, system)?.iter().rev().filter(|p| !p.tagged) {
            let (done, total) = plans::progress(ws, system, &p.version);
            let goal = p.title.as_deref().map(|t| format!("  {t}"));
            let goal = goal.unwrap_or_default();
            let text = format!("{}  (planned){goal}  {done} of {total}", p.version);
            rows.push((Shown::Planned(p.version.clone()), text));
        }
        for v in releases::versions(ws, system)? {
            let tag = releases::tag_for(ws, system, &v).unwrap_or_default();
            rows.push((Shown::Made(v.clone()), format!("{v}  {tag}")));
        }
        Ok(rows)
    }

    fn read_page(&mut self) {
        let View::Release { shown, .. } = &self.view else {
            return;
        };
        let mut now = shown.clone();
        // A plan whose release was made meanwhile is that release.
        if let Shown::Planned(v) = &now
            && matches!(plans::plan(&self.ws, &self.system, v), Ok(Some(p)) if p.tagged)
        {
            now = Shown::Made(v.clone());
        }
        match self.release_lines(&now) {
            Ok(read) => {
                if let View::Release { shown, lines, .. } = &mut self.view {
                    (*shown, *lines) = (now, Some(read));
                }
                let max = self.max_scroll();
                if let View::Release { scroll, .. } = &mut self.view {
                    *scroll = (*scroll).min(max);
                }
            }
            Err(e) => {
                self.back();
                self.notice(e, true);
            }
        }
    }

    fn release_lines(&self, shown: &Shown) -> Result<Vec<Part>, String> {
        let (ws, system) = (&self.ws, &self.system);
        let version = match shown {
            Shown::Planned(v) => return self.plan_lines(v),
            Shown::Composite(name) => {
                let c = releases::composite(ws, system, name)?;
                let path = c.path.to_string_lossy().replace('\\', "/");
                let mut out = vec![line(format!("{name}  {path}"), Ink::Title), blank()];
                for (s, v) in &c.entries {
                    let tag = releases::tag_for(ws, s, v);
                    let tag = tag.map(|t| format!("  tag {t}")).unwrap_or_default();
                    out.push(line(format!("{s} {v}{tag}"), Ink::Plain));
                }
                return Ok(out);
            }
            Shown::Made(v) => Some(v.as_str()),
            Shown::Unreleased => None,
        };
        let r = releases::release(ws, system, version)?;
        let mut out = vec![
            line(
                format!("{system} {}", version.unwrap_or("unreleased")),
                Ink::Title,
            ),
            line(
                format!(
                    "From {} to {}, {} commits.",
                    r.previous.as_deref().unwrap_or("the first commit"),
                    r.tag.as_deref().unwrap_or("HEAD"),
                    r.commits.len()
                ),
                Ink::Plain,
            ),
        ];
        match version {
            None => out.extend(
                releases::suggest(ws, &r)
                    .map(|v| line(format!("Suggested version: {v}"), Ink::Plain)),
            ),
            Some(v) => {
                if let Some(saved) = releases::message(ws, system, v)? {
                    out.extend([blank(), line("Saved notes".into(), Ink::Section)]);
                    out.push(Part::Markdown(saved));
                }
            }
        }
        out.extend([blank(), line("Release notes".into(), Ink::Section)]);
        out.push(match r.notes(ws) {
            n if n.is_empty() => line("nothing is released here".into(), Ink::Faint),
            n => Part::Markdown(n),
        });
        Ok(out)
    }

    /// A planned release against what has happened, as `release notes` shows it.
    fn plan_lines(&self, version: &str) -> Result<Vec<Part>, String> {
        let r = plans::review(&self.ws, &self.system, version)?;
        let p = &r.plan;
        let mut out = vec![
            line(format!("{} {} (planned)", p.system, p.version), Ink::Title),
            blank(),
            field("Goal:", p.title.clone().unwrap_or_default()),
            field("Tag:", p.tag.clone()),
        ];
        for w in &r.warnings {
            out.push(line(format!("Warning: {w}"), Ink::Plain));
        }
        out.extend([blank(), line("Draft notes".into(), Ink::Section)]);
        out.push(match p.notes.is_empty() {
            true => line("none: the generated notes are offered".into(), Ink::Faint),
            false => Part::Markdown(p.notes.clone()),
        });
        let mut block = |title: &str, tickets: &[usize]| {
            if tickets.is_empty() {
                return;
            }
            out.extend([blank(), line(title.into(), Ink::Section)]);
            for t in tickets {
                let i = &self.ws.items[*t];
                let status = i.ticket.as_ref().and_then(|t| t.status.as_deref());
                let status = status.unwrap_or_default();
                out.push(line(format!("{} {} [{status}]", i.id, i.title), Ink::Plain));
            }
        };
        block("Ready", &r.ready);
        block("Not finished", &r.unfinished);
        block("Not planned (named by unreleased commits)", &r.not_planned);
        block(
            "Done, with no commits since the latest release",
            &r.no_commits,
        );
        if r.ready.is_empty() && r.unfinished.is_empty() {
            let text = "No ticket is planned in this release: put tickets in it from Planning.";
            out.extend([blank(), line(text.into(), Ink::Faint)]);
        }
        Ok(out)
    }

    // ---- keys ----

    pub(super) fn releases_key(&mut self, k: KeyEvent) -> Effect {
        let page = usize::from(self.height.saturating_sub(4)).max(1);
        match k.code {
            KeyCode::Esc => self.go(Tab::Board),
            KeyCode::Char('q') => return Effect::Quit,
            KeyCode::Char('?') => self.modal = Some(Modal::Help),
            KeyCode::Char('c') => self.ask_plan(),
            KeyCode::Tab => self.next_system(),
            code => {
                let Some(r) = &mut self.releases else {
                    return Effect::None;
                };
                let last = r.rows.len().saturating_sub(1);
                match code {
                    KeyCode::Down | KeyCode::Char('j') => r.at = (r.at + 1).min(last),
                    KeyCode::Up | KeyCode::Char('k') => r.at = r.at.saturating_sub(1),
                    KeyCode::PageDown => r.at = (r.at + page).min(last),
                    KeyCode::PageUp => r.at = r.at.saturating_sub(page),
                    KeyCode::Char('g') => r.at = 0,
                    KeyCode::Char('G') => r.at = last,
                    KeyCode::Enter | KeyCode::Char('M') => {
                        if let Some((shown, _)) = r.rows.get(r.at) {
                            let shown = shown.clone();
                            if code == KeyCode::Enter {
                                self.open_release(shown);
                            } else {
                                self.ask_release(&shown);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        self.take_edit()
    }

    /// The keys of an open release besides scrolling.
    pub(super) fn release_page_key(&mut self, c: char) -> Effect {
        let View::Release { shown, .. } = &self.view else {
            return Effect::None;
        };
        let shown = shown.clone();
        match (c, &shown) {
            ('M', _) => self.ask_release(&shown),
            ('t' | 'V' | 'E', Shown::Planned(v)) => match plans::plan(&self.ws, &self.system, v) {
                Ok(Some(p)) => match c {
                    't' => {
                        let goal = p.title.clone().unwrap_or_default();
                        self.prompt("Goal", goal, Then::Goal(Box::new(p)));
                    }
                    'V' => self.prompt("Version", v.clone(), Then::Rename(Box::new(p))),
                    _ => {
                        self.edit = Some(EditRequest {
                            id: p.version.clone(),
                            text: p.notes.clone(),
                            what: Edited::PlanNotes(Box::new(p)),
                        })
                    }
                },
                Ok(None) => self.notice(format!("{v} is gone"), true),
                Err(e) => self.notice(e, true),
            },
            _ => {}
        }
        self.take_edit()
    }

    /// The editor a finished key asked for.
    pub(super) fn take_edit(&mut self) -> Effect {
        self.edit.take().map_or(Effect::None, Effect::Edit)
    }

    /// Writes `edit` over the plan as it was when the prompt or the editor
    /// opened; true when it was written.
    pub(super) fn edit_plan(&mut self, before: &Plan, edit: PlanEdit) -> bool {
        let version = before.version.clone();
        let now = plans::plan(&self.ws, &self.system, &version);
        let change = match now {
            Ok(Some(p)) if p == *before => plans::edit(&self.ws, &self.system, &version, &edit),
            Ok(_) => Err("the plan changed on disk".into()),
            Err(e) => Err(e),
        };
        let new = edit.rename.map(|v| v.trim().to_string());
        let written = self.save_plan(change, format!("{version}: saved"));
        if written && let (Some(v), View::Release { shown, .. }) = (new, &mut self.view) {
            *shown = Shown::Planned(v);
        }
        written
    }

    // ---- making a release (REL-011, REL-019) ----

    /// Starts making `shown`: asks for the version, or opens the notes.
    fn ask_release(&mut self, shown: &Shown) {
        match shown {
            Shown::Unreleased => {
                let next = releases::release(&self.ws, &self.system, None)
                    .map(|r| releases::suggest(&self.ws, &r).unwrap_or_default());
                match next {
                    Ok(v) => self.prompt("Version of the release", v, Then::ReleaseVersion),
                    Err(e) => self.notice(e, true),
                }
            }
            Shown::Planned(v) => self.write_notes(v),
            Shown::Made(_) => self.notice("this release is made", false),
            Shown::Composite(_) => {
                self.notice("a composite release is a file written by hand", false);
            }
        }
    }

    /// Opens the notes of release `version` in the editor, unless it cannot
    /// be made. Notes written before and not used come back.
    pub(super) fn write_notes(&mut self, version: &str) {
        match releases::preview(&self.ws, &self.system, version) {
            Ok(p) => {
                let text = match self.drafted(version) {
                    Some(d) => d.text.clone(),
                    None => p.notes.clone(),
                };
                self.edit = Some(EditRequest {
                    id: version.to_string(),
                    text,
                    what: Edited::ReleaseNotes { offered: p.notes },
                });
            }
            Err(e) => self.notice(e, true),
        }
    }

    fn drafted(&self, version: &str) -> Option<&Draft> {
        let mut all = self.drafts.iter();
        all.find(|d| d.system == self.system && d.version == version)
    }

    fn forget_draft(&mut self, version: &str) {
        let system = &self.system;
        self.drafts
            .retain(|d| d.system != *system || d.version != version);
    }

    /// The notes came back from the editor: says what will happen and asks.
    pub(super) fn ask_make(&mut self, version: String, offered: String, notes: &str) {
        if notes.is_empty() {
            return self.notice("the notes are empty; no release is made", true);
        }
        let notes = notes.to_string();
        // The draft or generated notes these were written on.
        let mut base = offered;
        let before = self.drafted(&version).map(|d| d.offered.clone());
        self.forget_draft(&version);
        // Only what a person wrote is kept for the next time.
        if notes != base.trim() {
            base = before.unwrap_or(base);
            self.drafts.push(Draft {
                system: self.system.clone(),
                version: version.clone(),
                offered: base.clone(),
                text: notes.clone(),
            });
        }
        // The files may have changed while the editor was open.
        self.reload();
        let p = match releases::preview(&self.ws, &self.system, &version) {
            Ok(p) => p,
            Err(e) => return self.notice(e, true),
        };
        let mut body = vec![format!("Tags {} as {} with these notes.", p.commit, p.tag)];
        body.push("Nothing is pushed.".into());
        if p.notes != base {
            let text = "Warning: the notes offered have changed since these were written.";
            body.push(text.into());
        }
        body.extend(p.warnings.iter().map(|w| format!("Warning: {w}.")));
        if !p.cleared.is_empty() {
            let ids = p.cleared.join(", ");
            body.push(format!("Unfinished tickets lose their release: {ids}."));
        }
        if !p.added.is_empty() {
            let ids = p.added.join(", ");
            body.push(format!(
                "Shipped tickets in no release get {version}: {ids}."
            ));
        }
        let label = format!("Make release {version}?");
        let make = Make {
            version,
            notes,
            preview: p,
        };
        self.confirm(label, Then::Make(Box::new(make)));
        if let Some(Modal::Choice(c)) = &mut self.modal {
            c.body = body;
        }
    }

    pub(super) fn queue_make(&mut self, make: Box<Make>) {
        self.notice("tagging…", false);
        self.queue(Work::Make(make));
    }

    fn make(&mut self, m: Make) {
        self.message = None;
        self.reload();
        match releases::preview(&self.ws, &self.system, &m.version) {
            Ok(p) if p == m.preview => {}
            Ok(_) => {
                let why = "the repository changed since the question; no release is made";
                return self.notice(why, true);
            }
            Err(e) => return self.notice(e, true),
        }
        let made = releases::create(&self.ws, &self.system, &m.version, Some(&m.notes));
        let c = match made {
            Ok(c) => c,
            Err(e) => return self.notice(e, true),
        };
        self.forget_draft(&m.version);
        self.reload();
        let tag = &c.tag;
        let mut notice = vec![format!(
            "Created tag {tag} on {}. Nothing is pushed: git push <remote> {tag}",
            c.commit
        )];
        if !c.cleared.is_empty() {
            let ids = c.cleared.join(", ");
            notice.push(format!("Unfinished tickets lost their release: {ids}."));
        }
        if !c.added.is_empty() {
            let ids = c.added.join(", ");
            notice.push(format!(
                "Shipped tickets in no release got {}: {ids}.",
                m.version
            ));
        }
        notice.extend(c.warnings.iter().map(|w| format!("Warning: {w}")));
        self.open_release(Shown::Made(m.version));
        if let View::Release { notice: n, .. } = &mut self.view {
            *n = notice;
        }
    }
}

fn blank() -> Part {
    line(String::new(), Ink::Plain)
}
