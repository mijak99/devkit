//! The terminal board's model: what is shown, what the keys do and the
//! writes they cause (TUI-002..009). Nothing here touches the terminal, so
//! tests drive it with keys.

mod actions;
mod board;
mod check;
mod keys;
mod lines;
mod planning;
mod releases;
mod settings;

use crate::markdown::Row;
use devkit_core::plans::Plan;
use devkit_core::search::Filter;
use devkit_core::{CheckItem, Checklist, Section, TicketDoc, Workspace};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub use check::{Check, Place, Renumber, Row as CheckRow, Rows as CheckRows};
use releases::{Draft, Work};
pub use releases::{Make, Releases, Shown};
pub use settings::{Change as SettingChange, Settings};

/// The views the top line names, by the digit that opens them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Board,
    Planning,
    Releases,
    Check,
    Settings,
}

pub const TABS: [(Tab, &str); 5] = [
    (Tab::Board, "Board"),
    (Tab::Planning, "Planning"),
    (Tab::Releases, "Releases"),
    (Tab::Check, "Check"),
    (Tab::Settings, "Settings"),
];

/// A column of cards: a status, or in planning a milestone or release.
pub struct Column {
    /// The value a ticket moved here gets.
    pub key: String,
    /// The milestone or planned release it stands for.
    pub id: Option<String>,
    pub title: String,
    /// The line below the heading (planning only).
    pub note: String,
    /// Whether it is a milestone or release whose tickets are all done.
    pub all_done: bool,
    /// Indexes into `ws.items`, in order.
    pub cards: Vec<usize>,
}

/// A part of the ticket view, not yet laid out to the width (TUI-004).
pub enum Part {
    Line(Row),
    /// The text of a free-text section.
    Markdown(String),
}

/// What is open in the shown tab.
pub enum View {
    /// Nothing: the tab itself.
    Board,
    Ticket {
        id: String,
        scroll: usize,
        lines: Vec<Part>,
        /// Showing the relationship picture instead of the text (TUI-009).
        graph: bool,
    },
    /// The list in `App::found` (TUI-014).
    Results,
    /// Any item but a ticket of the shown system, and a ticket whose ID is
    /// shared: its text, not to be edited.
    Item {
        place: Place,
        scroll: usize,
        lines: Vec<Part>,
    },
    /// A release opened from the releases view (TUI-016).
    Release {
        shown: Shown,
        scroll: usize,
        /// None until git has answered.
        lines: Option<Vec<Part>>,
        /// What making it did, above its lines until it is closed.
        notice: Vec<String>,
    },
}

/// A search over every kind; kept while one of its results is open.
pub struct Found {
    pub words: String,
    /// Indexes into `ws.items`, each with the line that matched.
    pub hits: Vec<(usize, String)>,
    pub at: usize,
}

#[derive(Clone)]
pub enum Field {
    Title,
    Status,
    Priority,
    Labels,
    Assignees,
    Milestone,
    Blockers,
    Release,
    AddItem(Checklist),
    /// Chosen from `check_items`, by position.
    RemoveItem,
    TickItem,
}

/// What a finished prompt or choice is for.
#[derive(Clone)]
pub enum Then {
    /// Live search; `before` is restored when it is cancelled.
    Search {
        before: String,
    },
    Create,
    Find,
    /// The ticket, the field and the file as it was when the prompt opened.
    Field(String, Field, String),
    FilterKey,
    FilterValue(&'static str),
    Milestone,
    /// Its ID, and the text of its file when it was asked about.
    CloseMilestone(String, String),
    /// A milestone's ID, and its file's text when the prompt opened.
    Retitle(String, String),
    /// A milestone's ID.
    Promote(String),
    PlanVersion,
    PlanGoal(String),
    /// The plan as it was when the prompt opened.
    Goal(Box<Plan>),
    Rename(Box<Plan>),
    ReleaseVersion,
    Make(Box<Make>),
    Since,
    MatrixKind {
        from: bool,
    },
    Renumber(Box<Renumber>),
    Setting(Box<SettingChange>),
    /// Nothing: a list that was only shown.
    Seen,
}

/// A list that scrolls by its selection.
#[derive(PartialEq, Eq, Hash)]
pub enum List {
    /// A column of cards, by its view and key.
    Column(Option<bool>, String),
    /// The columns themselves, sideways, by view.
    Columns(Option<bool>),
    Results,
    Releases,
    Findings,
    Matrix,
    Settings,
}

/// The first line to show of `len` in a window of `per` (TUI-020): `top`, the
/// one shown first until now, moved no further than it takes to show the
/// selection, lines `first` up to `end`. When that is too long its end shows.
pub(crate) fn scrolled(top: usize, first: usize, end: usize, per: usize, len: usize) -> usize {
    top.min(first)
        .max(end.saturating_sub(per))
        .min(len.saturating_sub(per))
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
    /// Lines above the options: what is asked, when the label is not enough.
    pub body: Vec<String>,
    /// How many wrapped lines of the body are scrolled away.
    pub scroll: usize,
    pub options: Vec<String>,
    pub at: usize,
    /// The first line of the options on the screen, kept by the view.
    pub top: Cell<usize>,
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

/// A text to edit outside the terminal (TUI-005).
pub struct EditRequest {
    /// The ticket's ID or the release's version.
    pub id: String,
    pub text: String,
    pub what: Edited,
}

/// What an edited text is.
pub enum Edited {
    Section {
        section: Section,
        path: PathBuf,
        /// The ticket file as read, which the write is checked against.
        base: String,
    },
    /// The draft notes of a planned release, as it was.
    PlanNotes(Box<Plan>),
    /// The notes of the release about to be made, and the ones offered.
    ReleaseNotes { offered: String },
}

/// The acceptance criteria, then the Definition of Done.
fn check_items(doc: &TicketDoc) -> Vec<(Checklist, CheckItem)> {
    let body = doc.body();
    [Checklist::AcceptanceCriteria, Checklist::DefinitionOfDone]
        .into_iter()
        .flat_map(|list| body.checklist(list).into_iter().map(move |i| (list, i)))
        .collect()
}

pub const FILTERS: [&str; 5] = ["label", "assignee", "milestone", "priority", "release"];
/// The choice that clears a field.
const NONE: &str = "none";
const PRIORITIES: [&str; 4] = ["high", "medium", "low", NONE];
const MESSAGE_SECONDS: u64 = 4;

pub struct App {
    root: PathBuf,
    pub ws: Workspace,
    pub system: String,
    pub systems: Vec<String>,
    stamp: String,
    pub cols: Vec<Column>,
    pub tab: Tab,
    /// Whether planning shows planned releases instead of milestones.
    pub by_release: bool,
    /// How many of `cols` stand for something configured; the rest are trailing.
    pub configured: usize,
    /// Whether to colour (TUI-008).
    pub color: bool,
    pub col: usize,
    pub row: usize,
    /// The selected ticket's ID, which the selection follows across reloads.
    sel: Option<String>,
    /// The card last selected in each column, by view and column key: its ID
    /// and its row.
    places: HashMap<(Option<bool>, String), (String, usize)>,
    /// The first line of each list on the screen, kept by the view.
    tops: RefCell<HashMap<List, usize>>,
    pub words: String,
    /// Filters in force, as (name, value).
    pub filters: Vec<(&'static str, String)>,
    /// Whether completed and archived tickets are shown too (TUI-012).
    pub all: bool,
    pub view: View,
    pub found: Option<Found>,
    /// The releases view's list; None until git has answered (TUI-016).
    pub releases: Option<Releases>,
    pub check: Check,
    pub settings: Settings,
    /// Whether the last write was refused for what it said, not for a file
    /// that changed.
    refused: bool,
    work: Vec<Work>,
    /// Release notes written and not used yet.
    drafts: Vec<Draft>,
    /// The text a finished key wants edited, on its way to the event loop.
    edit: Option<EditRequest>,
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
            tab: Tab::Board,
            by_release: false,
            configured: 0,
            color: true,
            col: 0,
            row: 0,
            sel: None,
            places: HashMap::new(),
            tops: RefCell::default(),
            words: String::new(),
            filters: Vec::new(),
            all: false,
            view: View::Board,
            found: None,
            releases: None,
            check: Check::default(),
            settings: Settings::default(),
            refused: false,
            work: Vec::new(),
            drafts: Vec::new(),
            edit: None,
            modal: None,
            message: None,
            width: 80,
            height: 24,
            web: None,
        };
        app.rebuild();
        Ok(app)
    }

    /// Where `list` is scrolled to, as `scrolled` has it, from where it was.
    pub(crate) fn scroll(
        &self,
        list: List,
        first: usize,
        end: usize,
        per: usize,
        len: usize,
    ) -> usize {
        let mut tops = self.tops.borrow_mut();
        let top = tops.entry(list).or_default();
        *top = scrolled(*top, first, end, per, len);
        *top
    }

    pub fn set_size(&mut self, width: u16, height: u16) {
        self.width = width;
        self.height = height;
    }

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
            release: get("release"),
        }
    }

    fn notice(&mut self, text: impl Into<String>, error: bool) {
        self.message = Some(Message {
            text: text.into(),
            error,
            at: Instant::now(),
        });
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
            let failed = self.message.as_ref().is_some_and(|m| m.error);
            if self.shown_items() != before && !failed {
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
}
