//! Items devkit knows about and where they come from.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Kind {
    Ticket,
    Draft,
    Milestone,
    Requirement,
    Adr,
    Design,
    /// A file matched by a system's `tests` paths; its ID is its path.
    Test,
    /// A git commit, read on request; its ID is the short hash.
    Commit,
}

impl Kind {
    pub const ALL: [Kind; 8] = [
        Kind::Ticket,
        Kind::Draft,
        Kind::Milestone,
        Kind::Requirement,
        Kind::Adr,
        Kind::Design,
        Kind::Test,
        Kind::Commit,
    ];

    /// The name used in configuration and on the command line.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Ticket => "ticket",
            Kind::Draft => "draft",
            Kind::Milestone => "milestone",
            Kind::Requirement => "requirement",
            Kind::Adr => "adr",
            Kind::Design => "design",
            Kind::Test => "test",
            Kind::Commit => "commit",
        }
    }

    pub fn from_name(name: &str) -> Option<Kind> {
        Kind::ALL
            .into_iter()
            .find(|k| k.name().eq_ignore_ascii_case(name.trim()))
    }
}

/// Where a ticket, draft or milestone file sits in the Backlog.md layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Location {
    Active,
    Completed,
    Archived,
}

/// A requirement's `Status:` line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReqStatus {
    Approved,
    Future,
    /// A value other than `approved` or `future`.
    Other(String),
    /// No `Status:` line after the heading.
    Missing,
}

/// A ticket's frontmatter fields and checklist progress, as written. A
/// field that does not parse reads as missing; `check` reports it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TicketFields {
    pub status: Option<String>,
    pub priority: Option<String>,
    pub milestone: Option<String>,
    /// The planned release the ticket is in (ADR 0026).
    pub release: Option<String>,
    pub created_date: Option<String>,
    pub updated_date: Option<String>,
    pub labels: Vec<String>,
    pub assignee: Vec<String>,
    pub dependencies: Vec<String>,
    pub ac_done: usize,
    pub ac_total: usize,
    /// Whether the Final Summary section has text.
    pub final_summary: bool,
    /// Earlier IDs, from `Renumbered: OLD -> NEW` lines in the notes.
    pub renumbered_from: Vec<String>,
    /// Board position (Backlog.md's `ordinal`).
    pub ordinal: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub system: String,
    pub kind: Kind,
    /// As written: `TASK-12`, `AUTH-003`, `0007`; a design document's path
    /// below `docs/design/` without `.md`; a test file's path.
    pub id: String,
    pub title: String,
    /// Relative to the repository root.
    pub path: PathBuf,
    /// 1-based line where the item starts.
    pub line: usize,
    pub location: Location,
    /// Set for requirements only.
    pub req_status: Option<ReqStatus>,
    /// Set for tickets, drafts and milestones.
    pub ticket: Option<TicketFields>,
}

/// A file devkit could not read as the item its location implies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Problem {
    pub path: PathBuf,
    pub line: usize,
    pub message: String,
}
