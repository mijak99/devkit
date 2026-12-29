//! Key handling: the board, ticket, modal and edit keys.

use super::{
    App, Choice, Effect, FILTERS, Field, Modal, NONE, PRIORITIES, Place, Prompt, TABS, Tab, Then,
    View, check_items,
};
use crate::view::CARD_HEIGHT;
use devkit_core::item::{Item, Kind, Location};
use devkit_core::{Checklist, Section, TicketDoc, plans, relations, renumber};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

impl App {
    pub fn key(&mut self, k: KeyEvent) -> Effect {
        if k.modifiers.contains(KeyModifiers::CONTROL) && k.code == KeyCode::Char('c') {
            return Effect::Quit;
        }
        if self.message.as_ref().is_some_and(|m| m.error) {
            self.message = None;
        }
        if let Some(m) = self.modal.take() {
            self.modal_key(m, k);
            return self.take_edit();
        }
        if k.code == KeyCode::Char('F') {
            let words = self.found.as_ref().map(|f| f.words.clone());
            self.modal = Some(Modal::Prompt(Prompt::new(
                "Find in tickets, requirements, ADRs and design documents",
                words.unwrap_or_default(),
                Then::Find,
            )));
            return Effect::None;
        }
        if let KeyCode::Char(c @ '1'..='9') = k.code
            && let Some((tab, _)) = TABS.get(c as usize - '1' as usize)
        {
            self.go(*tab);
            return Effect::None;
        }
        match self.view {
            View::Board if self.tab == Tab::Planning => match self.planning_key(k) {
                Some(e) => e,
                None => self.board_key(k),
            },
            View::Board if self.tab == Tab::Releases => self.releases_key(k),
            View::Board if self.tab == Tab::Check => self.check_view_key(k),
            View::Board if self.tab == Tab::Settings => self.settings_key(k),
            View::Board => self.board_key(k),
            View::Results => self.results_key(k),
            View::Ticket { .. } | View::Item { .. } | View::Release { .. } => self.page_key(k),
        }
    }

    /// Shows `tab` with nothing open in it. The selection stays on its ticket.
    pub(super) fn go(&mut self, tab: Tab) {
        self.found = None;
        self.view = View::Board;
        self.tab = tab;
        self.rebuild();
        self.refresh_view();
    }

    pub(super) fn next_system(&mut self) {
        if self.systems.len() < 2 {
            return;
        }
        let at = self.systems.iter().position(|s| *s == self.system);
        self.system = self.systems[(at.unwrap_or(0) + 1) % self.systems.len()].clone();
        (self.col, self.row, self.sel) = (0, 0, None);
        self.places.clear();
        self.rebuild();
        self.refresh_view();
    }

    fn results_key(&mut self, k: KeyEvent) -> Effect {
        let page = usize::from(self.height.saturating_sub(4) / 2).max(1);
        let Some(f) = &mut self.found else {
            self.view = View::Board;
            return Effect::None;
        };
        let last = f.hits.len().saturating_sub(1);
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') => {
                self.found = None;
                self.view = View::Board;
            }
            KeyCode::Down | KeyCode::Char('j') => f.at = (f.at + 1).min(last),
            KeyCode::Up | KeyCode::Char('k') => f.at = f.at.saturating_sub(1),
            KeyCode::PageDown => f.at = (f.at + page).min(last),
            KeyCode::PageUp => f.at = f.at.saturating_sub(page),
            KeyCode::Char('g') | KeyCode::Home => f.at = 0,
            KeyCode::Char('G') | KeyCode::End => f.at = last,
            KeyCode::Char('?') => self.modal = Some(Modal::Help),
            KeyCode::Enter => {
                if let Some(n) = f.hits.get(f.at).map(|h| h.0) {
                    self.open_item(n);
                }
            }
            _ => {}
        }
        Effect::None
    }

    /// Opens item `n`: a ticket of the shown system in the ticket view, any
    /// other as its text. The ticket view goes by the ID, so a ticket sharing
    /// its ID is shown as text too.
    pub(super) fn open_item(&mut self, n: usize) {
        let item = &self.ws.items[n];
        let ticket = item.kind == Kind::Ticket && item.system == self.system;
        self.view = if ticket && !self.ws.shares_id(n) {
            View::Ticket {
                id: item.id.clone(),
                scroll: 0,
                lines: self.ticket_lines(n),
                graph: false,
            }
        } else {
            View::Item {
                place: Place::of(item),
                scroll: 0,
                lines: self.item_lines(n),
            }
        };
    }

    pub(super) fn board_key(&mut self, k: KeyEvent) -> Effect {
        let rows = self.cols.get(self.col).map_or(0, |c| c.cards.len());
        // Planning has a line of its own above the cards.
        let above = 4 + u16::from(self.tab == Tab::Planning);
        let page = usize::from(self.height.saturating_sub(above) / CARD_HEIGHT).max(1);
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
            KeyCode::Left | KeyCode::Char('h') => {
                self.col = self.col.saturating_sub(1);
                self.row = self.row_in(self.col);
            }
            KeyCode::Right | KeyCode::Char('l') => {
                self.col = (self.col + 1).min(self.cols.len().saturating_sub(1));
                self.row = self.row_in(self.col);
            }
            KeyCode::Up | KeyCode::Char('k') => self.row = self.row.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') => self.row += 1,
            KeyCode::PageDown => self.row += page,
            KeyCode::PageUp => self.row = self.row.saturating_sub(page),
            KeyCode::Char('g') | KeyCode::Home => self.row = 0,
            KeyCode::Char('G') | KeyCode::End => self.row = rows.saturating_sub(1),
            KeyCode::Enter => {
                if let Some(n) = self.current_board() {
                    self.open_item(n);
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
                    body: Vec::new(),
                    scroll: 0,
                    top: Default::default(),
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
            KeyCode::Char('v') => {
                self.all = !self.all;
                self.rebuild();
                let hidden = |i: &Item| {
                    i.kind == Kind::Ticket
                        && i.system == self.system
                        && i.location != Location::Active
                };
                if self.all && !self.ws.items.iter().any(hidden) {
                    self.notice("no completed or archived tickets", false);
                }
            }
            KeyCode::Tab if self.systems.len() > 1 => {
                self.next_system();
            }
            KeyCode::Char('?') => self.modal = Some(Modal::Help),
            KeyCode::Char(c) => return self.edit_key(c).unwrap_or(Effect::None),
            _ => {}
        }
        // Moving the cursor may have left the end of the column.
        let len = self.cols.get(self.col).map_or(0, |c| c.cards.len());
        self.row = self.row.min(len.saturating_sub(1));
        self.select_row();
        Effect::None
    }

    /// The keys of an open ticket or other item.
    pub(super) fn page_key(&mut self, k: KeyEvent) -> Effect {
        let page = usize::from(self.height.saturating_sub(4)).max(1);
        let max = self.max_scroll();
        let ticket = matches!(self.view, View::Ticket { .. });
        let item = match &self.view {
            View::Item { place, .. } if renumber::can(place.kind) => Some(place.clone()),
            _ => None,
        };
        if let View::Ticket { graph, scroll, .. } = &mut self.view
            && k.code == KeyCode::Char('r')
        {
            *graph = !*graph;
            *scroll = 0;
            return Effect::None;
        }
        if let View::Ticket { scroll, .. }
        | View::Item { scroll, .. }
        | View::Release { scroll, .. } = &mut self.view
        {
            match k.code {
                KeyCode::Esc | KeyCode::Char('q') => self.back(),
                KeyCode::Down | KeyCode::Char('j') => *scroll = (*scroll + 1).min(max),
                KeyCode::Up | KeyCode::Char('k') => *scroll = scroll.saturating_sub(1),
                KeyCode::PageDown => *scroll = (*scroll + page).min(max),
                KeyCode::PageUp => *scroll = scroll.saturating_sub(page),
                KeyCode::Char('g') | KeyCode::Home => *scroll = 0,
                KeyCode::Char('G') | KeyCode::End => *scroll = max,
                KeyCode::Char('?') => self.modal = Some(Modal::Help),
                KeyCode::Char('I') if item.is_some() => {
                    if let Some(p) = item {
                        self.ask_renumber(p);
                    }
                }
                KeyCode::Char(c) if ticket => return self.edit_key(c).unwrap_or(Effect::None),
                KeyCode::Char(c) => return self.release_page_key(c),
                _ => {}
            }
        }
        Effect::None
    }

    pub(super) fn modal_key(&mut self, modal: Modal, k: KeyEvent) {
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
                KeyCode::Char(' ') if matches!(c.then, Then::Renumber(_)) => {
                    if let Then::Renumber(r) = c.then {
                        self.tick_renumber(*r, c.at);
                        // The same list again stays where it was scrolled to.
                        if let Some(Modal::Choice(again)) = &mut self.modal {
                            again.top = c.top;
                        }
                    }
                }
                KeyCode::Enter => self.submit_choice(c),
                KeyCode::Up | KeyCode::Char('k') => {
                    c.at = c.at.saturating_sub(1);
                    self.modal = Some(Modal::Choice(c));
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    c.at = (c.at + 1).min(c.options.len().saturating_sub(1));
                    self.modal = Some(Modal::Choice(c));
                }
                KeyCode::PageDown | KeyCode::PageUp | KeyCode::Home | KeyCode::End => {
                    // With text above the options these keys read it, and
                    // leave the answer to its question alone.
                    if c.body.is_empty() {
                        c.at = self.page_options(&c, k.code);
                    } else {
                        let (lines, seen) = self.choice_body(&c);
                        let last = lines.len() - seen;
                        c.scroll = match k.code {
                            KeyCode::PageDown => (c.scroll + seen.max(1)).min(last),
                            KeyCode::PageUp => c.scroll.saturating_sub(seen.max(1)),
                            KeyCode::Home => 0,
                            _ => last,
                        };
                    }
                    self.modal = Some(Modal::Choice(c));
                }
                _ => self.modal = Some(Modal::Choice(c)),
            },
        }
    }

    /// The option a paging key goes to. An option may take several lines, so a
    /// screen is counted in lines, and no option is passed without being shown.
    fn page_options(&self, c: &Choice, key: KeyCode) -> usize {
        let of: Vec<usize> = self.choice_options(c).into_iter().map(|o| o.0).collect();
        let last = c.options.len().saturating_sub(1);
        let rows = usize::from(self.height.saturating_sub(2));
        let last_line = of.iter().rposition(|o| *o == c.at).unwrap_or(0);
        match key {
            KeyCode::PageDown => of
                .get(last_line + rows + 1)
                .map_or(last, |beyond| (beyond - 1).max(c.at + 1)),
            KeyCode::PageUp => {
                // The first option that is whole in the screen above this one.
                let first_line = of.iter().position(|o| *o == c.at).unwrap_or(0);
                let top = first_line.saturating_sub(rows);
                let cut = top > 0 && of[top - 1] == of[top];
                let to = of.get(top).map_or(0, |o| o + usize::from(cut));
                to.min(c.at.saturating_sub(1))
            }
            KeyCode::Home => 0,
            _ => last,
        }
    }

    /// Opens the prompt, choice or editor for an editing key; None when `c`
    /// is not one, or there is no ticket.
    pub(super) fn edit_key(&mut self, c: char) -> Option<Effect> {
        let field = match c {
            't' => Field::Title,
            's' => Field::Status,
            'p' => Field::Priority,
            '#' => Field::Labels,
            'a' => Field::Assignees,
            'm' => Field::Milestone,
            'b' => Field::Blockers,
            'R' => Field::Release,
            '+' => Field::AddItem(Checklist::AcceptanceCriteria),
            'D' => Field::AddItem(Checklist::DefinitionOfDone),
            '-' => Field::RemoveItem,
            'x' => Field::TickItem,
            'E' | 'P' | 'N' | 'S' => {
                let section = match c {
                    'E' => Section::Description,
                    'P' => Section::Plan,
                    'N' => Section::Notes,
                    _ => Section::FinalSummary,
                };
                let n = self.current()?;
                return Some(self.edit_section(n, section));
            }
            'I' => {
                let place = Place::of(&self.ws.items[self.current()?]);
                self.ask_renumber(place);
                return Some(Effect::None);
            }
            'A' => {
                let n = self.current()?;
                self.archive(n);
                return Some(Effect::None);
            }
            _ => return None,
        };
        let n = self.current()?;
        self.ask(n, field);
        Some(Effect::None)
    }

    /// Opens the prompt or list for `field` of ticket `n`.
    pub(super) fn ask(&mut self, n: usize, field: Field) {
        let item = &self.ws.items[n];
        let base = match std::fs::read_to_string(self.root.join(&item.path)) {
            Ok(s) => s,
            Err(e) => {
                let why = format!("{}: {e}", item.path.display());
                return self.notice(why, true);
            }
        };
        let (id, t) = (item.id.clone(), item.ticket.clone().unwrap_or_default());
        let doc = TicketDoc::parse(&base);
        let then = Then::Field(id, field.clone(), base);
        let prompt =
            |label: &str, text: String| Modal::Prompt(Prompt::new(label, text, then.clone()));
        let choice = |label: &str, options: Vec<String>, current: Option<&str>| {
            let at = current
                .and_then(|c| options.iter().position(|o| o.eq_ignore_ascii_case(c)))
                .unwrap_or(0);
            Modal::Choice(Choice {
                label: label.into(),
                body: Vec::new(),
                scroll: 0,
                top: Default::default(),
                options,
                at,
                then: then.clone(),
            })
        };
        self.modal = Some(match field {
            Field::Title => prompt("Title", item.title.clone()),
            Field::Status => {
                let cfg = self
                    .ws
                    .system(&item.system)
                    .map(|s| self.ws.backlog_config(s));
                let statuses = match cfg {
                    Some(Ok(cfg)) => cfg.statuses,
                    Some(Err(e)) => return self.notice(e.to_string(), true),
                    None => return,
                };
                choice("Status", statuses, t.status.as_deref())
            }
            Field::Priority => choice(
                "Priority",
                PRIORITIES.iter().map(|s| s.to_string()).collect(),
                Some(t.priority.as_deref().unwrap_or(NONE)),
            ),
            Field::Labels => prompt("Labels (comma-separated)", t.labels.join(", ")),
            Field::Assignees => prompt("Assignees (comma-separated)", t.assignee.join(", ")),
            Field::Milestone => prompt("Milestone", t.milestone.clone().unwrap_or_default()),
            Field::Blockers => {
                let refs = doc.frontmatter().map(relations::blockers);
                let refs = refs.unwrap_or_default().join(", ");
                prompt("Blocked by (IDs, comma-separated)", refs)
            }
            Field::Release => {
                let found = match plans::plans(&self.ws, &item.system) {
                    Ok(p) => p,
                    // The release the ticket has can still be cleared.
                    Err(_) if t.release.is_some() => Vec::new(),
                    Err(e) => {
                        return self.notice(e, true);
                    }
                };
                let open = found.into_iter().filter(|p| !p.tagged);
                let mut options: Vec<String> = open.map(|p| p.version).collect();
                // The release the ticket has, though it is made or not planned.
                let now = t.release.clone().unwrap_or_else(|| NONE.into());
                if now != NONE && !options.contains(&now) {
                    options.insert(0, now.clone());
                }
                options.push(NONE.into());
                choice("Release", options, Some(&now))
            }
            Field::AddItem(Checklist::AcceptanceCriteria) => {
                prompt("New acceptance criterion", String::new())
            }
            Field::AddItem(Checklist::DefinitionOfDone) => {
                prompt("New Definition of Done item", String::new())
            }
            Field::RemoveItem | Field::TickItem => {
                let items = check_items(&doc);
                if items.is_empty() {
                    return self.notice("no acceptance criteria or Definition of Done", false);
                }
                let options = items.iter().map(|(list, i)| {
                    let mark = if i.checked { "x" } else { " " };
                    let list = match list {
                        Checklist::AcceptanceCriteria => "AC",
                        Checklist::DefinitionOfDone => "DoD",
                    };
                    format!("[{mark}] {list} #{} {}", i.index, i.text)
                });
                let label = match field {
                    Field::RemoveItem => "Remove item",
                    _ => "Tick or untick",
                };
                choice(&format!("{} · {label}", item.id), options.collect(), None)
            }
        });
    }
}
