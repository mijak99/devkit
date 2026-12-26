//! Building the board from the repository and keeping the selection.

use super::{App, Column, View};
use devkit_core::Workspace;
use devkit_core::item::{Item, Kind, Location};
use devkit_core::search::{self, Query};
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
                    && self.shows(i.location)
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
            View::Board => self.current_board(),
        }
    }

    pub(super) fn shown_items(&self) -> Vec<Item> {
        self.cols
            .iter()
            .flat_map(|c| c.cards.iter().map(|n| self.ws.items[*n].clone()))
            .collect()
    }

    // ---- reloading (TUI-007) ----

    pub(super) fn reload(&mut self) {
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
}
