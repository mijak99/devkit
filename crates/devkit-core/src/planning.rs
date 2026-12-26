//! The planning view's columns (WEB-011, TUI-015): a system's tickets by
//! milestone or by planned release, the same for every UI (ADR 0033).

use crate::item::{Item, Kind, Location};
use crate::{Workspace, plans, releases, settings, tickets};

/// What the columns are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum By {
    Milestone,
    Release,
}

/// A planning column with its tickets, ordered by status and then as on the
/// board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Column {
    /// The value a ticket moved here gets; empty for none.
    pub key: String,
    /// The active milestone's ID or the planned release's version; None for
    /// tickets in none and for a value that names none.
    pub id: Option<String>,
    /// The milestone's title, the release's goal, or the value as written.
    pub title: String,
    /// How many of its active and completed tickets are done, and how many
    /// there are, whichever are shown.
    pub done: usize,
    pub total: usize,
    /// Indexes into `ws.items` of the tickets shown.
    pub tickets: Vec<usize>,
}

impl Column {
    /// Whether it has tickets and all of them are done.
    pub fn all_done(&self) -> bool {
        self.id.is_some() && self.total > 0 && self.done == self.total
    }
}

/// `system`'s columns: tickets in none, the active milestones in ID order or
/// the planned releases with the lowest version first, then one per value that
/// names none of these. `shown` picks the tickets to list; it does not change
/// the progress. The value of a closed milestone or a made release gets a
/// column only with `archived`.
pub fn columns(
    ws: &Workspace,
    system: &str,
    by: By,
    archived: bool,
    shown: impl Fn(usize) -> bool,
) -> Result<Vec<Column>, String> {
    let sys = ws
        .system(system)
        .ok_or_else(|| format!("unknown system `{system}`"))?;
    let cfg = ws.backlog_config(sys).map_err(|e| e.to_string())?;
    let same = |a: &str, b: &str| a.trim().eq_ignore_ascii_case(b.trim());
    let column = |key: &str, id: Option<&str>, title: &str| Column {
        key: key.into(),
        id: id.map(String::from),
        title: title.into(),
        done: 0,
        total: 0,
        tickets: Vec::new(),
    };
    // Values that name something finished: tickets keep them as a record.
    let mut closed: Vec<String> = Vec::new();
    let mut columns = Vec::new();
    match by {
        By::Milestone => {
            columns.push(column("", None, "No milestone"));
            for m in settings::active_milestones(ws, system) {
                columns.push(column(&m.id, Some(&m.id), &m.title));
            }
            for m in ws
                .items_of(system)
                .filter(|i| i.kind == Kind::Milestone && i.location == Location::Archived)
            {
                closed.extend([m.id.clone(), m.title.clone()]);
            }
        }
        By::Release => {
            columns.push(column("", None, "No release"));
            for p in plans::plans(ws, system)?.iter().rev().filter(|p| !p.tagged) {
                let goal = p.title.as_deref().unwrap_or_default();
                columns.push(column(&p.version, Some(&p.version), goal));
            }
            closed = releases::versions(ws, system)?;
        }
    }
    let field = |i: &Item, of: fn(&crate::item::TicketFields) -> Option<String>| {
        i.ticket.as_ref().and_then(of).unwrap_or_default()
    };
    let status = |i: &Item| field(i, |t| t.status.clone());
    let mut all: Vec<usize> = (0..ws.items.len())
        .filter(|n| ws.items[*n].kind == Kind::Ticket && ws.items[*n].system == system)
        .collect();
    let last = cfg.statuses.len();
    all.sort_by_key(|n| {
        let i = &ws.items[*n];
        let rank = cfg.statuses.iter().position(|s| same(s, &status(i)));
        (rank.unwrap_or(last), tickets::order(i))
    });
    // Columns for values that name none come in the order of the files.
    let mut in_order = all.clone();
    in_order.sort_unstable();
    let value = |n: usize| match by {
        By::Milestone => field(&ws.items[n], |t| t.milestone.clone()),
        By::Release => field(&ws.items[n], |t| t.release.clone()),
    };
    let place = |columns: &[Column], v: &str| {
        columns.iter().position(|c| {
            same(&c.key, v) || by == By::Milestone && c.id.is_some() && same(&c.title, v)
        })
    };
    let counted = |n: usize| ws.items[n].location != Location::Archived;
    for n in in_order {
        let v = value(n);
        if (counted(n) || shown(n))
            && place(&columns, &v).is_none()
            && (archived || !closed.iter().any(|c| same(c, &v)))
        {
            columns.push(column(v.trim(), None, v.trim()));
        }
    }
    for n in all {
        let Some(at) = place(&columns, &value(n)) else {
            continue;
        };
        let c = &mut columns[at];
        if counted(n) {
            c.total += 1;
            let done = cfg
                .statuses
                .last()
                .is_some_and(|d| same(d, &status(&ws.items[n])));
            c.done += usize::from(done);
        }
        if shown(n) {
            c.tickets.push(n);
        }
    }
    Ok(columns)
}
