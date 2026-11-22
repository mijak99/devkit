//! The terminal board's model: what is shown, what the keys do and the
//! writes they cause (TUI-002..009). Nothing here touches the terminal, so
//! tests drive it with keys.

use crate::graph;
use crate::text;
use devkit_core::item::{Item, Kind, Location};
use devkit_core::relations::End;
use devkit_core::search::{self, Filter, Query};
use devkit_core::star;
use devkit_core::tickets::{self, TicketEdit};
use devkit_core::workspace::Change;
use devkit_core::{Checklist, Error, Section, TicketDoc, Workspace};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// A status column: indexes into `ws.items`, in board order.
pub struct Column {
    pub status: String,
    pub cards: Vec<usize>,
}

/// How a line of the ticket view is drawn (TUI-004).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Plain,
    /// The ticket's ID and title.
    Title,
    /// A section heading.
    Section,
    /// A field line; the first `n` bytes are its name.
    Field(usize),
    /// A checked checklist item.
    Checked,
}

impl Role {
    /// The role of the lines a wrapped line continues on.
    fn continued(self) -> Role {
        match self {
            Role::Field(_) => Role::Plain,
            r => r,
        }
    }
}

pub enum View {
    Board,
    Ticket {
        id: String,
        scroll: usize,
        lines: Vec<(String, Role)>,
        /// Showing the relationship picture instead of the text (TUI-009).
        graph: bool,
    },
}

#[derive(Clone)]
pub enum Field {
    Title,
    Status,
    Priority,
    Labels,
    Assignees,
    Milestone,
}

/// What a finished prompt or choice is for.
#[derive(Clone)]
pub enum Then {
    /// Live search; `before` is restored when it is cancelled.
    Search {
        before: String,
    },
    Create,
    /// The ticket, the field and the file as it was when the prompt opened.
    Field(String, Field, String),
    FilterKey,
    FilterValue(&'static str),
}

pub struct Prompt {
    pub label: String,
    pub text: String,
    /// In characters.
    pub cursor: usize,
    pub then: Then,
}

pub struct Choice {
    pub label: String,
    pub options: Vec<String>,
    pub at: usize,
    pub then: Then,
}

pub enum Modal {
    Prompt(Prompt),
    Choice(Choice),
    Help,
}

pub struct Message {
    pub text: String,
    pub error: bool,
    at: Instant,
}

/// What the event loop does after a key.
pub enum Effect {
    None,
    Quit,
    Edit(EditRequest),
}

/// A description to edit outside the terminal (TUI-005).
pub struct EditRequest {
    pub id: String,
    pub path: PathBuf,
    /// The ticket file as read, which the write is checked against.
    pub base: String,
    pub text: String,
}

pub const FILTERS: [&str; 4] = ["label", "assignee", "milestone", "priority"];
const PRIORITIES: [&str; 4] = ["high", "medium", "low", "none"];
const MESSAGE_SECONDS: u64 = 4;

pub struct App {
    root: PathBuf,
    pub ws: Workspace,
    pub system: String,
    pub systems: Vec<String>,
    stamp: String,
    pub cols: Vec<Column>,
    /// How many of `cols` are configured statuses; the rest are trailing.
    pub configured: usize,
    /// Whether to colour (TUI-008).
    pub color: bool,
    pub col: usize,
    pub row: usize,
    /// The selected ticket's ID, which the selection follows across reloads.
    sel: Option<String>,
    pub words: String,
    /// Filters in force, as (name, value).
    pub filters: Vec<(&'static str, String)>,
    pub view: View,
    pub modal: Option<Modal>,
    pub message: Option<Message>,
    pub width: u16,
    pub height: u16,
    /// Address of the web board served beside this one (TUI-011).
    pub web: Option<String>,
}

impl Prompt {
    fn new(label: &str, text: String, then: Then) -> Prompt {
        Prompt {
            label: label.into(),
            cursor: text.chars().count(),
            text,
            then,
        }
    }

    fn byte(&self, chars: usize) -> usize {
        self.text
            .char_indices()
            .nth(chars)
            .map_or(self.text.len(), |(b, _)| b)
    }

    /// Applies an editing key; true when the text changed.
    fn edit(&mut self, k: KeyEvent) -> bool {
        let len = self.text.chars().count();
        match k.code {
            KeyCode::Char(c) if typed(k.modifiers) => {
                self.text.insert(self.byte(self.cursor), c);
                self.cursor += 1;
                true
            }
            KeyCode::Backspace if self.cursor > 0 => {
                self.cursor -= 1;
                self.text.remove(self.byte(self.cursor));
                true
            }
            KeyCode::Delete if self.cursor < len => {
                self.text.remove(self.byte(self.cursor));
                true
            }
            KeyCode::Left => {
                self.cursor = self.cursor.saturating_sub(1);
                false
            }
            KeyCode::Right => {
                self.cursor = (self.cursor + 1).min(len);
                false
            }
            KeyCode::Home => {
                self.cursor = 0;
                false
            }
            KeyCode::End => {
                self.cursor = len;
                false
            }
            _ => false,
        }
    }
}

/// Whether a character key carries text. Ctrl or Alt alone make a shortcut,
/// but Windows reports AltGr, which types `@` or `{` on many layouts, as
/// both together.
fn typed(m: KeyModifiers) -> bool {
    let both = KeyModifiers::CONTROL | KeyModifiers::ALT;
    m.contains(both) || !m.intersects(both)
}

fn list(text: &str) -> Vec<String> {
    text.split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

impl App {
    /// Opens the board on `system`, else the first declared (TUI-001). The
    /// change stamp is taken before the files are read, so a change made while
    /// they are read differs from it and the next tick loads it (TUI-007).
    pub fn open(root: &Path, system: Option<&str>) -> Result<App, String> {
        let stamp = Workspace::change_stamp(root);
        let ws = devkit_index::open(root).map_err(|e| e.to_string())?;
        let systems: Vec<String> = ws.config.systems.iter().map(|s| s.name.clone()).collect();
        let system = match system {
            Some(s) => systems
                .iter()
                .find(|n| n.eq_ignore_ascii_case(s))
                .cloned()
                .ok_or_else(|| format!("unknown system `{s}`; systems: {}", systems.join(", ")))?,
            None => systems.first().cloned().ok_or("no system is declared")?,
        };
        let mut app = App {
            root: root.to_path_buf(),
            stamp,
            ws,
            system,
            systems,
            cols: Vec::new(),
            configured: 0,
            color: true,
            col: 0,
            row: 0,
            sel: None,
            words: String::new(),
            filters: Vec::new(),
            view: View::Board,
            modal: None,
            message: None,
            width: 80,
            height: 24,
            web: None,
        };
        app.rebuild();
        Ok(app)
    }

    pub fn set_size(&mut self, width: u16, height: u16) {
        self.width = width;
        self.height = height;
    }

    // ---- building the board (TUI-002, TUI-006) ----

    fn filter(&self) -> Filter {
        let get = |k: &str| {
            self.filters
                .iter()
                .find(|(n, _)| *n == k)
                .map(|(_, v)| v.clone())
        };
        Filter {
            status: None,
            label: get("label"),
            assignee: get("assignee"),
            milestone: get("milestone"),
            priority: get("priority"),
        }
    }

    fn notice(&mut self, text: impl Into<String>, error: bool) {
        self.message = Some(Message {
            text: text.into(),
            error,
            at: Instant::now(),
        });
    }

    /// Recomputes the columns from the workspace, the words and the
    /// filters, and puts the selection back on its ticket.
    fn rebuild(&mut self) {
        let narrowed: Option<HashSet<PathBuf>> =
            if self.words.trim().is_empty() && self.filters.is_empty() {
                None
            } else {
                match Query::new(
                    &self.words,
                    Some("ticket"),
                    vec![self.system.clone()],
                    self.filter(),
                ) {
                    Ok(q) => Some(
                        search::search(&self.ws, &q)
                            .into_iter()
                            .map(|h| h.item.path.clone())
                            .collect(),
                    ),
                    Err(e) => {
                        self.notice(e, true);
                        None
                    }
                }
            };
        let mut statuses = match self
            .ws
            .system(&self.system)
            .map(|s| self.ws.backlog_config(s))
        {
            Some(Ok(cfg)) => cfg.statuses,
            Some(Err(e)) => {
                self.notice(e.to_string(), true);
                Vec::new()
            }
            None => Vec::new(),
        };
        let mut shown: Vec<usize> = (0..self.ws.items.len())
            .filter(|n| {
                let i = &self.ws.items[*n];
                i.kind == Kind::Ticket
                    && i.system == self.system
                    && i.location == Location::Active
                    && narrowed.as_ref().is_none_or(|h| h.contains(&i.path))
            })
            .collect();
        shown.sort_by_key(|n| tickets::order(&self.ws.items[*n]));
        self.configured = statuses.len();
        let status_of = |n: usize| {
            self.ws.items[n]
                .ticket
                .as_ref()
                .and_then(|t| t.status.clone())
        };
        for n in &shown {
            if let Some(s) = status_of(*n)
                && !statuses.iter().any(|x| x.eq_ignore_ascii_case(&s))
            {
                statuses.push(s);
            }
        }
        self.cols = statuses
            .into_iter()
            .map(|status| Column {
                cards: shown
                    .iter()
                    .copied()
                    .filter(|n| status_of(*n).is_some_and(|s| s.eq_ignore_ascii_case(&status)))
                    .collect(),
                status,
            })
            .collect();
        self.place_selection();
    }

    fn place_selection(&mut self) {
        let found = self.sel.as_ref().and_then(|id| {
            self.cols.iter().enumerate().find_map(|(c, col)| {
                col.cards
                    .iter()
                    .position(|n| self.ws.items[*n].id == *id)
                    .map(|r| (c, r))
            })
        });
        if let Some((c, r)) = found {
            (self.col, self.row) = (c, r);
        } else {
            self.col = self.col.min(self.cols.len().saturating_sub(1));
            let len = self.cols.get(self.col).map_or(0, |c| c.cards.len());
            self.row = self.row.min(len.saturating_sub(1));
        }
        self.sel = self.current_board().map(|n| self.ws.items[n].id.clone());
    }

    fn current_board(&self) -> Option<usize> {
        self.cols.get(self.col)?.cards.get(self.row).copied()
    }

    fn find(&self, id: &str) -> Option<usize> {
        self.ws
            .items
            .iter()
            .position(|i| i.kind == Kind::Ticket && i.system == self.system && i.id == id)
    }

    /// The ticket the keys act on: the one open, else the selected card.
    pub fn current(&self) -> Option<usize> {
        match &self.view {
            View::Ticket { id, .. } => self.find(id),
            View::Board => self.current_board(),
        }
    }

    fn shown_items(&self) -> Vec<Item> {
        self.cols
            .iter()
            .flat_map(|c| c.cards.iter().map(|n| self.ws.items[*n].clone()))
            .collect()
    }

    // ---- reloading (TUI-007) ----

    fn reload(&mut self) {
        // Stamp first, as in `open`.
        let stamp = Workspace::change_stamp(&self.root);
        match devkit_index::open(&self.root) {
            Ok(ws) => self.ws = ws,
            Err(e) => self.notice(e.to_string(), true),
        }
        self.stamp = stamp;
        self.rebuild();
        if let View::Ticket {
            id, scroll, graph, ..
        } = &self.view
        {
            let (id, scroll, graph) = (id.clone(), *scroll, *graph);
            match self.find(&id) {
                Some(n) => {
                    let lines = self.ticket_lines(n);
                    self.view = View::Ticket {
                        id,
                        scroll,
                        lines,
                        graph,
                    };
                }
                None => {
                    self.view = View::Board;
                    self.notice(format!("{id} is gone"), true);
                }
            }
        }
    }

    /// Called when no key arrived: reloads when the files changed, and lets a
    /// message expire. True when the screen needs drawing again.
    pub fn tick(&mut self) -> bool {
        let stamp = Workspace::change_stamp(&self.root);
        self.tick_with(Some(stamp))
    }

    /// `tick` with the repository stamp taken elsewhere (the board takes it
    /// on its own thread); `None` when no new stamp arrived.
    pub fn tick_with(&mut self, stamp: Option<String>) -> bool {
        let mut dirty = false;
        if self
            .message
            .as_ref()
            .is_some_and(|m| !m.error && m.at.elapsed() > Duration::from_secs(MESSAGE_SECONDS))
        {
            self.message = None;
            dirty = true;
        }
        if stamp.is_some_and(|s| s != self.stamp) {
            let before = self.shown_items();
            self.reload();
            if self.shown_items() != before {
                self.notice("reloaded", false);
            }
            dirty = true;
        }
        dirty
    }

    /// Shows an error until the next key.
    pub fn fail(&mut self, text: impl Into<String>) {
        self.notice(text, true);
    }

    fn write_failed(&mut self, e: Error) {
        if matches!(e, Error::Changed(_)) {
            self.notice("the ticket changed on disk; the board is reloaded", true);
        } else {
            self.notice(e.to_string(), true);
        }
        self.reload();
    }

    // ---- keys ----

    pub fn key(&mut self, k: KeyEvent) -> Effect {
        if k.modifiers.contains(KeyModifiers::CONTROL) && k.code == KeyCode::Char('c') {
            return Effect::Quit;
        }
        if self.message.as_ref().is_some_and(|m| m.error) {
            self.message = None;
        }
        if let Some(m) = self.modal.take() {
            self.modal_key(m, k);
            return Effect::None;
        }
        if matches!(self.view, View::Ticket { .. }) {
            self.ticket_key(k)
        } else {
            self.board_key(k)
        }
    }

    fn board_key(&mut self, k: KeyEvent) -> Effect {
        let rows = self.cols.get(self.col).map_or(0, |c| c.cards.len());
        // Shift+arrow does what H/L/K/J do.
        if k.modifiers.contains(KeyModifiers::SHIFT) {
            match k.code {
                KeyCode::Left => {
                    return self.board_key(KeyEvent::new(KeyCode::Char('H'), KeyModifiers::SHIFT));
                }
                KeyCode::Right => {
                    return self.board_key(KeyEvent::new(KeyCode::Char('L'), KeyModifiers::SHIFT));
                }
                KeyCode::Up => {
                    return self.board_key(KeyEvent::new(KeyCode::Char('K'), KeyModifiers::SHIFT));
                }
                KeyCode::Down => {
                    return self.board_key(KeyEvent::new(KeyCode::Char('J'), KeyModifiers::SHIFT));
                }
                _ => {}
            }
        }
        match k.code {
            KeyCode::Char('q') => return Effect::Quit,
            KeyCode::Left | KeyCode::Char('h') => self.col = self.col.saturating_sub(1),
            KeyCode::Right | KeyCode::Char('l') => {
                self.col = (self.col + 1).min(self.cols.len().saturating_sub(1))
            }
            KeyCode::Up | KeyCode::Char('k') => self.row = self.row.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') => self.row += 1,
            KeyCode::Char('g') => self.row = 0,
            KeyCode::Char('G') => self.row = rows.saturating_sub(1),
            KeyCode::Enter => {
                if let Some(n) = self.current_board() {
                    self.view = View::Ticket {
                        id: self.ws.items[n].id.clone(),
                        scroll: 0,
                        lines: self.ticket_lines(n),
                        graph: false,
                    };
                }
            }
            KeyCode::Char('H') => self.move_column(-1),
            KeyCode::Char('L') => self.move_column(1),
            KeyCode::Char('K') => self.reorder(-1),
            KeyCode::Char('J') => self.reorder(1),
            KeyCode::Char('n') => {
                self.modal = Some(Modal::Prompt(Prompt::new(
                    "New ticket title",
                    String::new(),
                    Then::Create,
                )))
            }
            KeyCode::Char('/') => {
                self.modal = Some(Modal::Prompt(Prompt::new(
                    "Search",
                    self.words.clone(),
                    Then::Search {
                        before: self.words.clone(),
                    },
                )))
            }
            KeyCode::Char('f') => {
                self.modal = Some(Modal::Choice(Choice {
                    label: "Filter by".into(),
                    options: FILTERS.iter().map(|s| s.to_string()).collect(),
                    at: 0,
                    then: Then::FilterKey,
                }))
            }
            KeyCode::Esc => {
                self.words.clear();
                self.filters.clear();
                self.rebuild();
            }
            KeyCode::Tab if self.systems.len() > 1 => {
                let at = self
                    .systems
                    .iter()
                    .position(|s| *s == self.system)
                    .unwrap_or(0);
                self.system = self.systems[(at + 1) % self.systems.len()].clone();
                (self.col, self.row, self.sel) = (0, 0, None);
                self.rebuild();
            }
            KeyCode::Char('?') => self.modal = Some(Modal::Help),
            KeyCode::Char(c) => return self.edit_key(c).unwrap_or(Effect::None),
            _ => {}
        }
        // Moving the cursor may have left the column or the end of it.
        let len = self.cols.get(self.col).map_or(0, |c| c.cards.len());
        self.row = self.row.min(len.saturating_sub(1));
        self.sel = self.current_board().map(|n| self.ws.items[n].id.clone());
        Effect::None
    }

    fn ticket_key(&mut self, k: KeyEvent) -> Effect {
        let page = usize::from(self.height.saturating_sub(4)).max(1);
        let max = self.max_scroll();
        if let View::Ticket { scroll, graph, .. } = &mut self.view {
            match k.code {
                KeyCode::Esc | KeyCode::Char('q') => self.view = View::Board,
                KeyCode::Down | KeyCode::Char('j') => *scroll = (*scroll + 1).min(max),
                KeyCode::Up | KeyCode::Char('k') => *scroll = scroll.saturating_sub(1),
                KeyCode::PageDown => *scroll = (*scroll + page).min(max),
                KeyCode::PageUp => *scroll = scroll.saturating_sub(page),
                KeyCode::Char('g') => *scroll = 0,
                KeyCode::Char('G') => *scroll = max,
                KeyCode::Char('r') => {
                    *graph = !*graph;
                    *scroll = 0;
                }
                KeyCode::Char('?') => self.modal = Some(Modal::Help),
                KeyCode::Char(c) => return self.edit_key(c).unwrap_or(Effect::None),
                _ => {}
            }
        }
        Effect::None
    }

    fn modal_key(&mut self, modal: Modal, k: KeyEvent) {
        match modal {
            Modal::Help => {}
            Modal::Prompt(mut p) => match k.code {
                KeyCode::Esc => {
                    if let Then::Search { before } = &p.then {
                        self.words = before.clone();
                        self.rebuild();
                    }
                }
                KeyCode::Enter => self.submit_prompt(p),
                _ => {
                    if p.edit(k) && matches!(p.then, Then::Search { .. }) {
                        self.words = p.text.clone();
                        self.rebuild();
                    }
                    self.modal = Some(Modal::Prompt(p));
                }
            },
            Modal::Choice(mut c) => match k.code {
                KeyCode::Esc => {}
                KeyCode::Enter => self.submit_choice(c),
                KeyCode::Up | KeyCode::Char('k') => {
                    c.at = c.at.saturating_sub(1);
                    self.modal = Some(Modal::Choice(c));
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    c.at = (c.at + 1).min(c.options.len().saturating_sub(1));
                    self.modal = Some(Modal::Choice(c));
                }
                _ => self.modal = Some(Modal::Choice(c)),
            },
        }
    }

    // ---- moving (TUI-003) ----

    fn move_column(&mut self, d: isize) {
        let (Some(n), Some(to)) = (self.current_board(), self.col.checked_add_signed(d)) else {
            return;
        };
        let Some(status) = self.cols.get(to).map(|c| c.status.clone()) else {
            return;
        };
        self.do_move(n, &status, None, None);
    }

    /// Places the ticket relative to the card shown above or below it.
    fn reorder(&mut self, d: isize) {
        let Some(col) = self.cols.get(self.col) else {
            return;
        };
        let (Some(n), Some(next)) = (self.current_board(), self.row.checked_add_signed(d)) else {
            return;
        };
        let Some(&other) = col.cards.get(next) else {
            return;
        };
        let (status, other) = (col.status.clone(), self.ws.items[other].id.clone());
        if d < 0 {
            self.do_move(n, &status, None, Some(&other));
        } else {
            self.do_move(n, &status, Some(&other), None);
        }
    }

    fn do_move(&mut self, n: usize, status: &str, after: Option<&str>, before: Option<&str>) {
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
    fn saved(&mut self, saved: tickets::Saved, done: String) {
        self.reload();
        match (saved.committed, saved.warning) {
            (_, Some(w)) => self.notice(format!("{done}; {w}"), true),
            (Some(_), None) => self.notice(format!("{done} (committed)"), false),
            (None, None) => self.notice(done, false),
        }
    }

    // ---- editing and creating (TUI-005) ----

    /// Opens the prompt, choice or editor for an editing key; None when `c`
    /// is not one, or there is no ticket.
    fn edit_key(&mut self, c: char) -> Option<Effect> {
        let field = match c {
            't' => Field::Title,
            's' => Field::Status,
            'p' => Field::Priority,
            '#' => Field::Labels,
            'a' => Field::Assignees,
            'm' => Field::Milestone,
            'E' => {
                let n = self.current()?;
                return Some(self.edit_description(n));
            }
            _ => return None,
        };
        let n = self.current()?;
        let item = &self.ws.items[n];
        let base = match std::fs::read_to_string(self.root.join(&item.path)) {
            Ok(s) => s,
            Err(e) => {
                let why = format!("{}: {e}", item.path.display());
                self.notice(why, true);
                return Some(Effect::None);
            }
        };
        let (id, t) = (item.id.clone(), item.ticket.clone().unwrap_or_default());
        let then = Then::Field(id, field.clone(), base);
        let prompt =
            |label: &str, text: String| Modal::Prompt(Prompt::new(label, text, then.clone()));
        let choice = |label: &str, options: Vec<String>, current: Option<&str>| {
            let at = current
                .and_then(|c| options.iter().position(|o| o.eq_ignore_ascii_case(c)))
                .unwrap_or(0);
            Modal::Choice(Choice {
                label: label.into(),
                options,
                at,
                then: then.clone(),
            })
        };
        self.modal = Some(match field {
            Field::Title => prompt("Title", item.title.clone()),
            Field::Status => {
                let configured = self.cols[..self.configured].iter();
                let statuses = configured.map(|c| c.status.clone()).collect();
                choice("Status", statuses, t.status.as_deref())
            }
            Field::Priority => choice(
                "Priority",
                PRIORITIES.iter().map(|s| s.to_string()).collect(),
                Some(t.priority.as_deref().unwrap_or("none")),
            ),
            Field::Labels => prompt("Labels (comma-separated)", t.labels.join(", ")),
            Field::Assignees => prompt("Assignees (comma-separated)", t.assignee.join(", ")),
            Field::Milestone => prompt("Milestone", t.milestone.clone().unwrap_or_default()),
        });
        Some(Effect::None)
    }

    fn edit_description(&mut self, n: usize) -> Effect {
        let item = &self.ws.items[n];
        let path = item.path.clone();
        match std::fs::read_to_string(self.root.join(&path)) {
            Ok(base) => Effect::Edit(EditRequest {
                id: item.id.clone(),
                text: TicketDoc::parse(&base)
                    .body()
                    .section(Section::Description)
                    .unwrap_or_default(),
                path,
                base,
            }),
            Err(e) => {
                self.notice(format!("{}: {e}", path.display()), true);
                Effect::None
            }
        }
    }

    /// Writes the description the editor returned. True when `tmp`, which
    /// holds the text, must stay because the write was refused (TUI-007).
    pub fn finish_edit(&mut self, req: EditRequest, edited: &str, tmp: &Path) -> bool {
        let edited = edited.trim();
        if edited == req.text.trim() {
            return false;
        }
        let kept = format!("; your text is kept in {}", tmp.display());
        let Some(n) = self.find(&req.id) else {
            self.notice(format!("{} is gone{kept}", req.id), true);
            return true;
        };
        let Some(sys) = self.ws.system(&self.ws.items[n].system) else {
            return true;
        };
        let edit = TicketEdit {
            description: Some(edited.to_string()),
            ..TicketEdit::default()
        };
        let text = match tickets::edit(&self.ws, sys, &req.base, &edit) {
            Ok(t) => t,
            Err(e) => {
                self.notice(format!("{e}{kept}"), true);
                return true;
            }
        };
        let change = Change {
            path: req.path.clone(),
            expected: Some(req.base.clone()),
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
                self.saved(saved, format!("{}: description saved", req.id));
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

    fn submit_prompt(&mut self, p: Prompt) {
        match p.then {
            Then::Search { .. } => {}
            Then::Create => self.create(p.text),
            Then::Field(id, f, base) => self.edit_field(&id, f, &p.text, &base),
            _ => {}
        }
    }

    fn submit_choice(&mut self, c: Choice) {
        let picked = c.options[c.at].clone();
        match c.then {
            Then::Field(id, f, base) => self.edit_field(&id, f, &picked, &base),
            Then::FilterKey => {
                let key = FILTERS[c.at];
                let mut values: Vec<String> = Vec::new();
                let tickets = self.ws.items.iter().filter(|i| {
                    i.kind == Kind::Ticket
                        && i.system == self.system
                        && i.location == Location::Active
                });
                for it in tickets {
                    let t = it.ticket.clone().unwrap_or_default();
                    let have: Vec<String> = match key {
                        "label" => t.labels,
                        "assignee" => t.assignee,
                        "milestone" => t.milestone.into_iter().collect(),
                        _ => t.priority.into_iter().collect(),
                    };
                    for v in have {
                        if !values.iter().any(|x| x.eq_ignore_ascii_case(&v)) {
                            values.push(v);
                        }
                    }
                }
                values.sort();
                values.insert(0, "Any".into());
                self.modal = Some(Modal::Choice(Choice {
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
            _ => {}
        }
    }

    /// Edits one field of the file as it was when the prompt opened; a file
    /// that has changed since is refused (TUI-007).
    fn edit_field(&mut self, id: &str, f: Field, text: &str, base: &str) {
        let mut edit = TicketEdit::default();
        match f {
            Field::Title => edit.title = Some(text.to_string()),
            Field::Status => edit.status = Some(text.to_string()),
            Field::Priority => {
                edit.priority = Some(if text == "none" {
                    String::new()
                } else {
                    text.to_string()
                })
            }
            Field::Labels => edit.labels = Some(list(text)),
            Field::Assignees => edit.assignee = Some(list(text)),
            Field::Milestone => edit.milestone = Some(text.trim().to_string()),
        }
        let Some(item) = self.find(id).map(|n| &self.ws.items[n]) else {
            return self.notice(format!("{id} is gone"), true);
        };
        let Some(sys) = self.ws.system(&item.system) else {
            return;
        };
        let path = item.path.clone();
        let new = match tickets::edit(&self.ws, sys, base, &edit) {
            Ok(t) => t,
            Err(e) => return self.notice(e, true),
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
            }
            Err(e) => self.write_failed(e),
        }
    }

    fn create(&mut self, title: String) {
        let Some(sys) = self.ws.system(&self.system) else {
            return;
        };
        let edit = TicketEdit {
            title: Some(title),
            status: self.cols.get(self.col).map(|c| c.status.clone()),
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

    // ---- the ticket view (TUI-004) ----

    fn ticket_lines(&self, n: usize) -> Vec<(String, Role)> {
        let item = &self.ws.items[n];
        let text = std::fs::read_to_string(self.root.join(&item.path)).unwrap_or_default();
        let doc = TicketDoc::parse(&text);
        let fm = doc.frontmatter();
        let l = |k: &str| fm.and_then(|f| f.get_list(k).ok()).unwrap_or_default();
        let s = |k: &str| {
            fm.and_then(|f| f.get_str(k).ok().flatten())
                .unwrap_or_default()
        };
        let blockers: Vec<String> = self
            .ws
            .links(n)
            .iter()
            .filter(|l| l.name.eq_ignore_ascii_case("blocked by"))
            .map(|l| match l.other {
                End::Item(i) => star::label(&self.ws, *i).id,
                End::Missing(r) => r.clone(),
            })
            .collect();
        let field =
            |name: &str, value: String| (format!("{name:<12}{value}"), Role::Field(name.len()));
        let mut out = vec![
            (format!("{}  {}", item.id, s("title")), Role::Title),
            (String::new(), Role::Plain),
            field("Status:", s("status")),
            field("Priority:", s("priority")),
            field("Labels:", l("labels").join(", ")),
            field("Assignees:", l("assignee").join(", ")),
            field("Milestone:", s("milestone")),
            field("Blocked by:", blockers.join(", ")),
        ];
        let body = doc.body();
        let mut section = |title: &str, lines: Vec<(String, Role)>| {
            if lines.iter().any(|(l, _)| !l.trim().is_empty()) {
                out.push((String::new(), Role::Plain));
                out.push((title.to_string(), Role::Section));
                out.extend(lines);
            }
        };
        let prose = |t: Option<String>| -> Vec<(String, Role)> {
            t.unwrap_or_default()
                .lines()
                .map(|l| (l.to_string(), Role::Plain))
                .collect()
        };
        section("Description", prose(body.section(Section::Description)));
        for (title, list) in [
            ("Acceptance criteria", Checklist::AcceptanceCriteria),
            ("Definition of done", Checklist::DefinitionOfDone),
        ] {
            let checklist = body.checklist(list);
            let items = checklist.iter().map(|i| {
                let mark = if i.checked { "x" } else { " " };
                let role = if i.checked {
                    Role::Checked
                } else {
                    Role::Plain
                };
                (format!("[{mark}] #{} {}", i.index, i.text), role)
            });
            section(title, items.collect());
        }
        section("Implementation plan", prose(body.section(Section::Plan)));
        section("Implementation notes", prose(body.section(Section::Notes)));
        section("Final summary", prose(body.section(Section::FinalSummary)));
        out
    }

    /// The ticket view's lines wrapped to the screen.
    pub fn wrapped(&self) -> Vec<(String, Role)> {
        let View::Ticket { lines, graph, .. } = &self.view else {
            return Vec::new();
        };
        if *graph {
            let rows = graph::plain(&self.graph_rows());
            return rows.into_iter().map(|r| (r, Role::Plain)).collect();
        }
        let width = usize::from(self.width.saturating_sub(2));
        lines
            .iter()
            .flat_map(|(l, role)| {
                let mut parts = text::wrap(l, width).into_iter();
                let first = parts.next().map(|p| (p, *role));
                first
                    .into_iter()
                    .chain(parts.map(|p| (p, role.continued())))
            })
            .collect()
    }

    /// The relationship picture of the open ticket, drawn to the screen's
    /// width (TUI-009).
    pub fn graph_rows(&self) -> Vec<graph::Row> {
        match self.current() {
            Some(n) => graph::rows(&self.ws, n, usize::from(self.width.saturating_sub(2))),
            None => Vec::new(),
        }
    }

    fn max_scroll(&self) -> usize {
        self.wrapped()
            .len()
            .saturating_sub(usize::from(self.height.saturating_sub(4)))
    }
}
