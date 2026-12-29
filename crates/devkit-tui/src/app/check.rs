//! The check view: findings, the matrix, and renumbering an item (TUI-017).

use super::releases::Work;
use super::{App, Choice, Effect, Modal, Tab, Then, View};
use devkit_core::check::{self, Severity};
use devkit_core::item::{Item, Kind};
use devkit_core::renumber::{self, Renumbering, SharedFile};
use devkit_core::{Error, Workspace, search};
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use std::collections::HashMap;
use std::path::PathBuf;

/// What tells an item from others with its ID, also after the files are read again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub system: String,
    pub kind: Kind,
    pub id: String,
    pub path: PathBuf,
    pub line: usize,
}

impl Place {
    pub(super) fn of(i: &Item) -> Place {
        Place {
            system: i.system.clone(),
            kind: i.kind,
            id: i.id.clone(),
            path: i.path.clone(),
            line: i.line,
        }
    }

    /// The item in `ws`: the one in the same file when there is one, nearest
    /// to the line.
    pub(super) fn find(&self, ws: &Workspace) -> Option<usize> {
        let same = |i: &Item| i.system == self.system && i.kind == self.kind && i.id == self.id;
        let items = ws.items.iter().enumerate().filter(|(_, i)| same(i));
        items
            .min_by_key(|(_, i)| (i.path != self.path, i.line.abs_diff(self.line)))
            .map(|(n, _)| n)
    }
}

/// A row of the findings or the matrix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub text: String,
    /// An error, or a gap in the matrix.
    pub bad: bool,
    /// The item it opens. Rows without one are headings, or about a file
    /// that holds no item.
    pub opens: Option<Place>,
    /// Whether the cursor stops at it.
    pub stop: bool,
    /// Whether it is about a shared ID that can get another number.
    renumbers: bool,
    warning: bool,
    /// The item of the matrix a row belongs to: two can reach the same one.
    under: String,
}

/// A list as last read, with the row chosen in it.
#[derive(Default)]
pub struct Rows {
    pub rows: Vec<Row>,
    pub at: usize,
    pub summary: String,
    pub why: Option<String>,
}

pub struct Check {
    /// Showing the matrix instead of the findings.
    pub matrix: bool,
    /// The revision whose later commits are checked; none when empty.
    pub since: String,
    pub errors_only: bool,
    pub from: Kind,
    pub to: Kind,
    pub gaps: bool,
    pub future: bool,
    /// What each list was read for, and the list; None until it is read.
    findings: Option<(String, Rows)>,
    rows: Option<(String, Rows)>,
}

impl Default for Check {
    fn default() -> Check {
        Check {
            matrix: false,
            since: String::new(),
            errors_only: false,
            from: Kind::Requirement,
            to: Kind::Test,
            gaps: false,
            future: false,
            findings: None,
            rows: None,
        }
    }
}

/// The renumbering a person is asked about.
#[derive(Debug, Clone)]
pub struct Renumber {
    place: Place,
    plan: Renumbering,
    shared: Vec<SharedFile>,
}

fn lines_text(f: &SharedFile) -> String {
    let lines: Vec<String> = f.lines.iter().map(usize::to_string).collect();
    let what = if lines.len() == 1 { "line" } else { "lines" };
    format!("{}  {what} {}", slash(&f.path), lines.join(", "))
}

fn slash(p: &std::path::Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

fn many(n: usize, what: &str) -> String {
    format!("{n} {what}{}", if n == 1 { "" } else { "s" })
}

impl App {
    /// What the shown list is read for: a list read for something else is
    /// not shown.
    fn check_key(&self) -> String {
        let c = &self.check;
        match c.matrix {
            false => format!("{} {}", self.system, c.since),
            true => format!(
                "{} {} {} {}",
                self.system,
                c.from.name(),
                c.to.name(),
                c.future
            ),
        }
    }

    /// The list shown in the check view; None until it is read.
    pub fn check_list(&self) -> Option<&Rows> {
        let list = match self.check.matrix {
            true => &self.check.rows,
            false => &self.check.findings,
        };
        let (key, rows) = list.as_ref()?;
        (*key == self.check_key()).then_some(rows)
    }

    fn check_rows(&mut self) -> Option<&mut Rows> {
        self.check_list()?;
        let list = match self.check.matrix {
            true => &mut self.check.rows,
            false => &mut self.check.findings,
        };
        list.as_mut().map(|(_, r)| r)
    }

    /// Whether `r` is among the rows shown: errors only, or only gaps, when asked.
    pub fn check_shows(&self, r: &Row) -> bool {
        match self.check.matrix {
            true => !self.check.gaps || r.bad,
            false => !self.check.errors_only || !r.warning,
        }
    }

    pub(super) fn read_check(&mut self) {
        let read = match self.check.matrix {
            true => self.read_matrix(),
            false => self.read_findings(),
        };
        let read = read.unwrap_or_else(|e| Rows {
            why: Some(e),
            ..Rows::default()
        });
        let key = self.check_key();
        // The selection stays on its row.
        let old = self.check_rows().map(|r| (r.rows.get(r.at).cloned(), r.at));
        let mut new = read;
        if let Some((row, at)) = old {
            let rows = new.rows.iter().enumerate();
            let same = rows.filter(|(_, r)| Some(*r) == row.as_ref());
            let nearest = same.min_by_key(|(n, _)| n.abs_diff(at));
            new.at = nearest.map_or(at, |(n, _)| n);
        }
        match self.check.matrix {
            true => self.check.rows = Some((key, new)),
            false => self.check.findings = Some((key, new)),
        }
        self.settle_check();
    }

    /// Puts the cursor on a row that is shown and can be chosen: the next, else the last.
    fn settle_check(&mut self) {
        let stops = self.check_stops();
        if let Some(r) = self.check_rows() {
            let next = stops.iter().find(|n| **n >= r.at).or(stops.last());
            r.at = next.copied().unwrap_or(0);
        }
    }

    fn check_stops(&self) -> Vec<usize> {
        let rows = self.check_list().map(|r| r.rows.as_slice()).unwrap_or(&[]);
        let stops = rows.iter().enumerate();
        stops
            .filter(|(_, r)| r.stop && self.check_shows(r))
            .map(|(n, _)| n)
            .collect()
    }

    fn read_findings(&self) -> Result<Rows, String> {
        let since = Some(self.check.since.clone()).filter(|s| !s.is_empty());
        let opts = check::Options {
            since,
            ..Default::default()
        };
        let mut found = check::check(&self.ws, &opts);
        let why = check::take_since_error(&mut found);
        check::keep_systems(&self.ws, &mut found, &[&self.system]);
        let errors = found
            .iter()
            .filter(|f| f.severity == Severity::Error)
            .count();
        let mut summary = format!(
            "{}, {}",
            many(errors, "error"),
            many(found.len() - errors, "warning")
        );
        if found.is_empty() {
            summary = match (&opts.since, &why) {
                (Some(rev), None) => format!("No findings. Commits since {rev} were checked."),
                _ => "No findings. No commits were checked.".into(),
            };
        }
        let mut rows: Vec<Row> = Vec::new();
        let mut file = None;
        for (n, f) in found.iter().enumerate() {
            let warning = f.severity == Severity::Warning;
            if file != Some(&f.path) {
                file = Some(&f.path);
                // A file with only warnings goes when they are hidden.
                let quiet = found[n..]
                    .iter()
                    .take_while(|o| o.path == f.path)
                    .all(|o| o.severity == Severity::Warning);
                rows.push(Row {
                    text: f.path.clone(),
                    bad: false,
                    opens: None,
                    stop: false,
                    renumbers: false,
                    warning: quiet,
                    under: String::new(),
                });
            }
            let line = match f.line {
                0 => String::new(),
                n => n.to_string(),
            };
            let commit = f.path.strip_prefix("commit ").map(|hash| Place {
                system: String::new(),
                kind: Kind::Commit,
                id: hash.into(),
                path: PathBuf::new(),
                line: 0,
            });
            let item = f.item(&self.ws).map(|n| Place::of(&self.ws.items[n]));
            rows.push(Row {
                text: format!(
                    "  {:<7} {line:>4}  {:<9}  {}",
                    f.severity.name(),
                    f.rule,
                    f.message
                ),
                bad: !warning,
                opens: commit.or(item),
                stop: true,
                renumbers: f.renumbers(&self.ws),
                warning,
                under: String::new(),
            });
        }
        Ok(Rows {
            rows,
            at: 0,
            summary,
            why,
        })
    }

    /// The matrix goes through commits, which the board's workspace does not hold.
    fn read_matrix(&self) -> Result<Rows, String> {
        let c = &self.check;
        let mut ws = devkit_index::open(&self.root).map_err(|e| e.to_string())?;
        ws.add_history()?;
        let row = |text: String, bad: bool, opens: Option<usize>, source: usize| Row {
            text,
            bad,
            opens: opens.map(|n| Place::of(&ws.items[n])),
            stop: true,
            renumbers: false,
            warning: false,
            under: ws.items[source].id.clone(),
        };
        let name = |n: usize| {
            let i = &ws.items[n];
            let id = match i.system == self.system || i.system.is_empty() {
                true => i.id.clone(),
                false => format!("{}:{}", i.system, i.id),
            };
            match i.title.is_empty() || i.title == i.id {
                true => id,
                false => format!("{id} {}", i.title),
            }
        };
        let (mut rows, mut gaps, mut all) = (Vec::new(), 0, 0);
        for r in devkit_index::matrix(&ws, c.from, c.to, c.future) {
            let system = &ws.items[r.source].system;
            if !system.is_empty() && *system != self.system {
                continue;
            }
            all += 1;
            if r.hits.is_empty() {
                gaps += 1;
                rows.push(row(
                    format!("{}  none", name(r.source)),
                    true,
                    Some(r.source),
                    r.source,
                ));
                continue;
            }
            rows.push(row(name(r.source), false, Some(r.source), r.source));
            for h in &r.hits {
                let last = h.path.len().saturating_sub(1);
                let path = h
                    .path
                    .iter()
                    .enumerate()
                    .map(|(n, (relation, i))| match n == last {
                        true => relation.clone(),
                        false => format!("{relation} {} > ", ws.items[*i].id),
                    });
                let path: String = path.collect();
                rows.push(row(
                    format!("  {}  {path}", name(h.target)),
                    false,
                    Some(h.target),
                    r.source,
                ));
            }
        }
        Ok(Rows {
            rows,
            at: 0,
            summary: format!(
                "{gaps} of {all} {} items reach no {} item.",
                c.from.name(),
                c.to.name()
            ),
            why: None,
        })
    }

    // ---- keys ----

    pub(super) fn check_view_key(&mut self, k: KeyEvent) -> Effect {
        let page = usize::from(self.height.saturating_sub(5)).max(1);
        let matrix = self.check.matrix;
        match k.code {
            KeyCode::Esc => self.go(Tab::Board),
            KeyCode::Char('q') => return Effect::Quit,
            KeyCode::Char('?') => self.modal = Some(Modal::Help),
            KeyCode::Tab => self.next_system(),
            KeyCode::Char('o') => {
                self.check.matrix = !matrix;
                self.refresh_view();
            }
            KeyCode::Char('s') if !matrix => {
                let since = self.check.since.clone();
                self.prompt(
                    "Check the commits since (tag or revision)",
                    since,
                    Then::Since,
                );
            }
            KeyCode::Char('e') if !matrix => {
                self.check.errors_only = !self.check.errors_only;
                self.settle_check();
            }
            KeyCode::Char('g') if matrix => {
                self.check.gaps = !self.check.gaps;
                self.settle_check();
            }
            KeyCode::Char('u') if matrix => {
                self.check.future = !self.check.future;
                self.refresh_view();
            }
            KeyCode::Char(c @ ('f' | 't')) if matrix => {
                let now = if c == 'f' {
                    self.check.from
                } else {
                    self.check.to
                };
                self.modal = Some(Modal::Choice(Choice {
                    label: if c == 'f' { "From" } else { "To" }.into(),
                    body: Vec::new(),
                    scroll: 0,
                    top: Default::default(),
                    options: Kind::ALL.iter().map(|k| k.name().to_string()).collect(),
                    at: Kind::ALL.iter().position(|k| *k == now).unwrap_or(0),
                    then: Then::MatrixKind { from: c == 'f' },
                }));
            }
            code => {
                let stops = self.check_stops();
                let Some(r) = self.check_rows() else {
                    return Effect::None;
                };
                let at = stops.iter().position(|n| *n == r.at).unwrap_or(0);
                let last = stops.len().saturating_sub(1);
                let to = match code {
                    KeyCode::Down | KeyCode::Char('j') => (at + 1).min(last),
                    KeyCode::Up | KeyCode::Char('k') => at.saturating_sub(1),
                    KeyCode::PageDown => (at + page).min(last),
                    KeyCode::PageUp => at.saturating_sub(page),
                    KeyCode::Char('g') | KeyCode::Home => 0,
                    KeyCode::Char('G') | KeyCode::End => last,
                    KeyCode::Enter | KeyCode::Char('I') => {
                        if stops.is_empty() {
                            return Effect::None;
                        }
                        let row = r.rows[r.at].clone();
                        self.check_row_key(&row, code == KeyCode::Enter);
                        return Effect::None;
                    }
                    _ => return Effect::None,
                };
                r.at = stops.get(to).copied().unwrap_or(0);
            }
        }
        Effect::None
    }

    fn check_row_key(&mut self, row: &Row, open: bool) {
        match (&row.opens, open) {
            (Some(p), true) => self.open_place(p.clone()),
            (None, true) => self.notice("this file holds no item", false),
            (Some(p), false) if row.renumbers => self.ask_renumber(p.clone()),
            (_, false) => self.notice("only a finding about a shared ID is renumbered here", false),
        }
    }

    /// Opens the item at `place`.
    pub(super) fn open_place(&mut self, place: Place) {
        if place.kind != Kind::Commit {
            return match place.find(&self.ws) {
                Some(n) => self.open_item(n),
                None => self.notice(format!("{} is gone", place.id), true),
            };
        }
        let item = Item {
            system: place.system.clone(),
            kind: Kind::Commit,
            id: place.id.clone(),
            title: String::new(),
            path: PathBuf::new(),
            line: 0,
            location: devkit_core::item::Location::Active,
            req_status: None,
            ticket: None,
        };
        match search::content(&self.ws, &item, &mut HashMap::new()) {
            Ok(message) => {
                self.view = View::Item {
                    lines: vec![
                        super::lines::line(
                            format!("commit {}", place.id),
                            crate::markdown::Ink::Title,
                        ),
                        super::lines::line(String::new(), crate::markdown::Ink::Plain),
                        super::Part::Markdown(message),
                    ],
                    place,
                    scroll: 0,
                }
            }
            Err(e) => self.notice(e, true),
        }
    }

    // ---- renumbering (IDS-003, IDS-005) ----

    /// Says what renumbering the item will change, and asks.
    pub(super) fn ask_renumber(&mut self, place: Place) {
        self.offer(place, &[], 0, None);
    }

    /// The item to renumber. Another item with its ID is not it.
    fn renumbered(&mut self, place: &Place) -> Option<usize> {
        let n = place.find(&self.ws);
        let n = n.filter(|n| self.ws.items[*n].path == place.path);
        if n.is_none() {
            let gone = format!("{} is gone from {}", place.id, slash(&place.path));
            self.notice(gone, true);
        }
        n
    }

    fn offer(&mut self, place: Place, rewrite: &[PathBuf], at: usize, why: Option<&str>) {
        let Some(n) = self.renumbered(&place) else {
            return;
        };
        let (plan, shared) = match renumber::offer(&self.ws, n, rewrite) {
            Ok(o) => o,
            Err(e) => return self.notice(e, true),
        };
        let mut body: Vec<String> = why.map(String::from).into_iter().collect();
        body.push(self.ws.items[n].title.clone());
        body.push(match &plan.moved {
            Some((from, to)) => {
                let name = to.file_name().unwrap_or_default().to_string_lossy();
                format!("File: {} -> {name}", slash(from))
            }
            None => format!("File: {}", slash(&place.path)),
        });
        if !plan.updated.is_empty() {
            let files: Vec<String> = plan.updated.iter().map(|p| slash(p)).collect();
            body.push(format!("Updated: {}", files.join(", ")));
        }
        if !shared.is_empty() {
            body.push(format!(
                "Left unchanged, because another item is {} too. Tick a file to change its references as well.",
                plan.old
            ));
        }
        self.modal = Some(Modal::Choice(Choice {
            label: format!("Renumber {} to {}", plan.old, plan.new),
            body,
            scroll: 0,
            top: Default::default(),
            options: shared
                .iter()
                .map(|f| format!("[{}] {}", if f.rewrite { "x" } else { " " }, lines_text(f)))
                .collect(),
            at: at.min(shared.len().saturating_sub(1)),
            then: Then::Renumber(Box::new(Renumber {
                place,
                plan,
                shared,
            })),
        }));
    }

    /// Ticks or unticks the chosen file.
    pub(super) fn tick_renumber(&mut self, r: Renumber, at: usize) {
        let mut shared = r.shared;
        if let Some(f) = shared.get_mut(at) {
            f.rewrite = !f.rewrite;
        }
        self.offer(r.place, &ticked(&shared), at, None);
    }

    /// Writes what was shown; when it would be something else by this time,
    /// nothing is written and the question shows it as it is.
    pub(super) fn renumber(&mut self, r: Renumber) {
        const CHANGED: &str = "The files changed after this was shown, so nothing was written.";
        self.reload();
        let rewrite = ticked(&r.shared);
        let Some(n) = self.renumbered(&r.place) else {
            return;
        };
        match renumber::offer(&self.ws, n, &rewrite) {
            Ok((plan, _)) if plan == r.plan => {}
            Ok(_) => return self.offer(r.place, &rewrite, 0, Some(CHANGED)),
            Err(e) => return self.notice(e, true),
        }
        let saved = match renumber::apply(&self.ws, n, &r.plan) {
            Ok(saved) => saved,
            Err(Error::Changed(_)) => {
                self.reload();
                return self.offer(r.place, &rewrite, 0, Some(CHANGED));
            }
            Err(e) => return self.notice(format!("{e}; nothing written"), true),
        };
        let (old, new) = (r.plan.old, r.plan.new);
        let place = Place {
            id: new.clone(),
            path: r.plan.moved.map_or(r.place.path, |(_, to)| to),
            ..r.place
        };
        // The open item is the one that has the new ID.
        self.view = View::Board;
        self.sel = Some(new.clone());
        self.saved(saved, format!("renumbered {old} to {new}"));
        if let Some(n) = place.find(&self.ws) {
            self.open_item(n);
        }
        let left: Vec<String> = r
            .shared
            .iter()
            .filter(|f| !f.rewrite)
            .map(lines_text)
            .collect();
        if !left.is_empty() {
            self.modal = Some(Modal::Choice(Choice {
                label: format!("References to {old} left unchanged"),
                body: Vec::new(),
                scroll: 0,
                top: Default::default(),
                options: left,
                at: 0,
                then: Then::Seen,
            }));
        }
    }
}

fn ticked(shared: &[SharedFile]) -> Vec<PathBuf> {
    let on = shared.iter().filter(|f| f.rewrite);
    on.map(|f| f.path.clone()).collect()
}

impl App {
    /// Reads what the shown view waits for again after this draw.
    pub(super) fn refresh_view(&mut self) {
        self.refresh_releases();
        if self.tab == Tab::Check {
            self.queue(Work::Check);
        }
        self.load_settings();
    }
}
