//! Items devkit knows about and where they come from.

use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Ticket,
    Draft,
    Milestone,
    Requirement,
    Adr,
    Design,
    /// A file matched by a system's `tests` paths; its ID is its path.
    Test,
}

/// Where a ticket, draft or milestone file sits in the Backlog.md layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Location {
    Active,
    Completed,
    Archived,
}

/// A requirement's `Status:` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReqStatus {
    Approved,
    Future,
    /// A value other than `approved` or `future`.
    Other(String),
    /// No `Status:` line after the heading.
    Missing,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub system: String,
    pub kind: Kind,
    /// As written: `TASK-12`, `AUTH-003`, `0007`; a design document's path
    /// below `docs/design/` without `.md`.
    pub id: String,
    pub title: String,
    /// Relative to the repository root.
    pub path: PathBuf,
    /// 1-based line where the item starts.
    pub line: usize,
    pub location: Location,
    /// Set for requirements only.
    pub req_status: Option<ReqStatus>,
}

/// A file devkit could not read as the item its location implies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub path: PathBuf,
    pub line: usize,
    pub message: String,
}
