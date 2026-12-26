//! Building the board from the repository and keeping the selection.

use super::{App, Column, Found, Place, Tab, View};
use devkit_core::Workspace;
use devkit_core::item::{Item, Kind, Location};
use devkit_core::planning::{self, By};
use devkit_core::search::{self, Filter, Query};
use devkit_core::tickets;
use std::collections::HashSet;
use std::path::PathBuf;

impl App {
    // ---- building the board (TUI-002, TUI-006) ----
    /// Recomputes the columns from the workspace, the words and the
    /// filters, and puts the selection back on its ticket.
    pub(super) fn rebuild(&mut self) {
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
        let shows = |n: usize| {
            let i = &self.ws.items[n];
            i.kind == Kind::Ticket
                && i.system == self.system
                && self.shows(i.location)
                && narrowed.as_ref().is_none_or(|h| h.contains(&i.path))
        };
        if self.tab == Tab::Planning {
            let by = |b| planning::columns(&self.ws, &self.system, b, self.all, shows);
            let (columns, why) = match self.by_release {
                true => match by(By::Release) {
                    Ok(c) => (Ok(c), None),
                    // Without a tag pattern, say: there is nothing to plan.
                    Err(e) => (by(By::Milestone), Some(e)),
                },
                false => (by(By::Milestone), None),
            };
            self.by_release &= why.is_none();
            let why = why.or_else(|| columns.as_ref().err().cloned());
            let columns = columns.unwrap_or_default();
            self.configured = columns
                .iter()
                .rposition(|c| c.id.is_some() || c.key.is_empty())
                .map_or(0, |n| n + 1);
            let none = !columns.iter().any(|c| c.id.is_some());
            let by_release = self.by_release;
            self.cols = columns
                .into_iter()
                .map(|c| Column {
                    note: match (c.all_done(), &c.id) {
                        (true, _) if !by_release => "All done: C close".into(),
                        (_, Some(_)) => format!("{} of {} done", c.done, c.total),
                        _ if !none || !c.key.is_empty() => String::new(),
                        _ if by_release => "no planned releases: c plans one".into(),
                        _ => "no milestones: c creates one".into(),
                    },
                    all_done: c.all_done(),
                    key: c.key,
                    id: c.id,
                    title: c.title,
                    cards: c.tickets,
                })
                .collect();
            self.place_selection();
            if let Some(e) = why {
                self.notice(e, true);
            }
            return;
        }
        let mut shown: Vec<usize> = (0..self.ws.items.len()).filter(|n| shows(*n)).collect();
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
                key: status.clone(),
                id: None,
                title: status,
                note: String::new(),
                all_done: false,
            })
            .collect();
        self.place_selection();
    }

    /// TUI-012
    pub(super) fn shows(&self, l: Location) -> bool {
        self.all || l == Location::Active
    }

    pub(super) fn place_selection(&mut self) {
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

    pub(super) fn current_board(&self) -> Option<usize> {
        self.cols.get(self.col)?.cards.get(self.row).copied()
    }

    pub(super) fn find(&self, id: &str) -> Option<usize> {
        self.ws
            .items
            .iter()
            .position(|i| i.kind == Kind::Ticket && i.system == self.system && i.id == id)
    }

    /// The ticket the keys act on: the one open, else the selected card.
    pub fn current(&self) -> Option<usize> {
        match &self.view {
            View::Ticket { id, .. } => self.find(id),
            View::Board if !matches!(self.tab, Tab::Board | Tab::Planning) => None,
            View::Board => self.current_board(),
            View::Results | View::Item { .. } | View::Release { .. } => None,
        }
    }

    pub(super) fn shown_items(&self) -> Vec<Item> {
        self.cols
            .iter()
            .flat_map(|c| c.cards.iter().map(|n| self.ws.items[*n].clone()))
            .collect()
    }

    // ---- every kind (TUI-014) ----

    /// Lists every item of the shown system that holds `words`.
    pub(super) fn find_all(&mut self, words: String, at: usize) {
        let systems = vec![self.system.clone()];
        let hits = match Query::new(&words, None, systems, Filter::default()) {
            Ok(q) => search::search(&self.ws, &q),
            Err(e) => return self.notice(e, true),
        };
        let place = |h: &Item| self.ws.items.iter().position(|i| std::ptr::eq(i, h));
        let hits: Vec<(usize, String)> = hits
            .into_iter()
            .filter_map(|h| Some((place(h.item)?, h.snippet)))
            .collect();
        let at = at.min(hits.len().saturating_sub(1));
        self.found = Some(Found { words, hits, at });
    }

    /// Closes what is open: to the results it was opened from, else the board.
    pub(super) fn back(&mut self) {
        self.view = match self.found {
            Some(_) => View::Results,
            None => View::Board,
        };
    }

    // ---- reloading (TUI-007) ----

    pub(super) fn reload(&mut self) {
        // The chosen result is found again by its ID, wherever it is listed then.
        let chosen = self.found.as_ref().and_then(|f| {
            let item = &self.ws.items[f.hits.get(f.at)?.0];
            Some((item.kind, item.id.clone()))
        });
        let open = match &self.view {
            View::Ticket { id, .. } => self.find(id).map(|n| Place::of(&self.ws.items[n])),
            _ => None,
        };
        // Stamp first, as in `open`.
        let stamp = Workspace::change_stamp(&self.root);
        match devkit_index::open(&self.root) {
            Ok(ws) => {
                self.ws = ws;
                let systems = self.ws.config.systems.iter();
                self.systems = systems.map(|s| s.name.clone()).collect();
                if !self.systems.contains(&self.system) {
                    // What is open is about the system that is gone, and must
                    // not end up in another one.
                    let gone = std::mem::replace(&mut self.system, self.systems[0].clone());
                    (self.modal, self.found, self.view) = (None, None, View::Board);
                    self.notice(format!("system `{gone}` is gone"), true);
                }
            }
            Err(e) => self.notice(e.to_string(), true),
        }
        self.stamp = stamp;
        self.rebuild();
        self.refresh_view();
        if let Some(f) = self.found.take() {
            self.find_all(f.words, f.at);
            if let Some(f) = &mut self.found {
                let is = |(n, _): &(usize, String)| {
                    let item = &self.ws.items[*n];
                    chosen
                        .as_ref()
                        .is_some_and(|(k, id)| item.kind == *k && item.id == *id)
                };
                f.at = f.hits.iter().position(is).unwrap_or(f.at);
            }
        }
        // A commit does not change.
        if let View::Item { place, scroll, .. } = &self.view
            && place.kind != Kind::Commit
        {
            let (id, scroll) = (place.id.clone(), *scroll);
            match place.find(&self.ws) {
                Some(n) => {
                    self.view = View::Item {
                        place: Place::of(&self.ws.items[n]),
                        scroll,
                        lines: self.item_lines(n),
                    };
                }
                None => {
                    self.back();
                    self.notice(format!("{id} is gone"), true);
                }
            }
        }
        if let View::Ticket {
            id, scroll, graph, ..
        } = &self.view
        {
            let (id, scroll, graph) = (id.clone(), *scroll, *graph);
            // Edits go by the ID, so a ticket that shares it by this time is
            // shown as text.
            let shared = open.and_then(|p| p.find(&self.ws));
            if let Some(n) = shared.filter(|n| self.ws.shares_id(*n)) {
                return self.open_item(n);
            }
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
                    self.back();
                    self.notice(format!("{id} is gone"), true);
                }
            }
        }
    }
}
