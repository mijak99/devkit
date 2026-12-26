//! `check`: flow's rules and the graph's integrity as findings with rule,
//! severity, file and line (CHECK-001). Each rule is one function.

use crate::item::{Item, Kind, Location, ReqStatus};
use crate::relations::End;
use crate::{Workspace, commits, git};
use std::collections::{BTreeSet, HashMap};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Error,
    Warning,
}

impl Severity {
    pub fn name(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// A requirement ID such as `CHECK-002`, or `read` for a file devkit
    /// could not read as the item its location implies.
    pub rule: &'static str,
    pub severity: Severity,
    /// Relative to the root with `/` separators, or `commit <hash>`.
    pub path: String,
    /// 1-based; 0 when the finding is about the whole file or a commit.
    pub line: usize,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct Options {
    /// Check the commits after this revision (CHECK-008).
    pub since: Option<String>,
    /// The migrations whose old shapes are errors (CHECK-010).
    pub migrations: &'static [crate::migrate::Migration],
}

impl Default for Options {
    fn default() -> Self {
        Options {
            since: None,
            migrations: crate::migrate::MIGRATIONS,
        }
    }
}

/// Every finding in the workspace, sorted by path, line and rule.
pub fn check(ws: &Workspace, opts: &Options) -> Vec<Finding> {
    let mut f = Vec::new();
    read_problems(ws, &mut f);
    dangling(ws, &mut f);
    duplicates(ws, &mut f);
    if git::is_repository(&ws.root) {
        adr_immutable(ws, &mut f);
    } else {
        f.push(finding(
            "CHECK-004",
            Severity::Warning,
            "devkit.toml",
            0,
            "not a git repository, so accepted ADRs were not checked".into(),
        ));
    }
    supersession(ws, &mut f);
    end_state(ws, &mut f);
    unverified(ws, &mut f);
    if let Some(rev) = &opts.since {
        commits(ws, rev, &mut f);
    }
    handover(ws, &mut f);
    requirement_status(ws, &mut f);
    outdated(ws, opts.migrations, &mut f);
    f.sort_by(|a, b| (&a.path, a.line, a.rule).cmp(&(&b.path, b.line, b.rule)));
    f
}

/// Takes out git's reason for not knowing the revision in `Options::since`,
/// which a UI shows beside that revision.
pub fn take_since_error(findings: &mut Vec<Finding>) -> Option<String> {
    let at = findings.iter().position(|f| f.path == NO_REVISION)?;
    Some(findings.remove(at).message)
}

/// Keeps the findings in files of `systems`, in files of no system and about
/// commits (SYS-005).
pub fn keep_systems(ws: &Workspace, findings: &mut Vec<Finding>, systems: &[&str]) {
    findings.retain(|f| {
        f.path.starts_with("commit ")
            || ws
                .system_of(Path::new(&f.path))
                .is_none_or(|s| systems.contains(&s.name.as_str()))
    });
}

impl Finding {
    /// The item this is about, as an index into `items`: for a requirement
    /// the one whose heading is at or above the line. None for a commit, which
    /// `path` names, and for a file or line that holds no item.
    pub fn item(&self, ws: &Workspace) -> Option<usize> {
        let here = ws.items.iter().enumerate().filter(|(_, i)| {
            i.path == Path::new(&self.path) && (i.kind != Kind::Requirement || i.line <= self.line)
        });
        here.max_by_key(|(_, i)| i.line).map(|(n, _)| n)
    }

    /// Whether this is about an item sharing its ID that `renumber` can give
    /// another one (CHECK-003, IDS-003).
    pub fn renumbers(&self, ws: &Workspace) -> bool {
        self.rule == "CHECK-003"
            && self
                .item(ws)
                .is_some_and(|n| crate::renumber::can(ws.items[n].kind))
    }
}

fn finding(
    rule: &'static str,
    severity: Severity,
    path: &str,
    line: usize,
    message: String,
) -> Finding {
    Finding {
        rule,
        severity,
        path: path.to_string(),
        line,
        message,
    }
}

fn slash(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

fn at(rule: &'static str, severity: Severity, item: &Item, message: String) -> Finding {
    finding(rule, severity, &slash(&item.path), item.line, message)
}

/// Files that cannot be read as the item their location implies.
fn read_problems(ws: &Workspace, f: &mut Vec<Finding>) {
    for p in &ws.problems {
        f.push(finding(
            "read",
            Severity::Error,
            &slash(&p.path),
            p.line,
            p.message.clone(),
        ));
    }
}

/// CHECK-002. References in past commits cannot be corrected, so only
/// files are checked here; CHECK-008 checks new commits.
fn dangling(ws: &Workspace, f: &mut Vec<Finding>) {
    for r in ws
        .relations
        .iter()
        .filter(|r| !r.path.to_string_lossy().starts_with("commit "))
    {
        for end in [&r.from, &r.to] {
            if let End::Missing(m) = end {
                f.push(finding(
                    "CHECK-002",
                    Severity::Error,
                    &slash(&r.path),
                    r.line,
                    format!("`{}` reference {m} names no item", r.name),
                ));
            }
        }
    }
}

/// CHECK-003
fn duplicates(ws: &Workspace, f: &mut Vec<Finding>) {
    let mut seen: HashMap<(&str, Kind, String), &Item> = HashMap::new();
    for item in &ws.items {
        if matches!(item.kind, Kind::Design | Kind::Test) {
            continue;
        }
        let key = (item.system.as_str(), item.kind, item.id.to_lowercase());
        match seen.get(&key) {
            Some(first) => f.push(at(
                "CHECK-003",
                Severity::Error,
                item,
                format!(
                    "{} {} is also {}:{}; renumber one of them",
                    item.kind.name(),
                    item.id,
                    slash(&first.path),
                    first.line
                ),
            )),
            None => {
                seen.insert(key, item);
            }
        }
    }
}

/// The `Status:` of an ADR, as written; `None` when it has none or an empty one.
pub fn adr_status(ws: &Workspace, adr: &Item) -> Option<String> {
    let text = std::fs::read_to_string(ws.root.join(&adr.path)).ok()?;
    status_line(&text)
        .filter(|s| !s.is_empty())
        .map(String::from)
}

fn status_line(text: &str) -> Option<&str> {
    text.lines()
        .find_map(|l| l.strip_prefix("Status:"))
        .map(str::trim)
}

fn without_status(text: &str) -> String {
    text.lines()
        .filter(|l| !l.starts_with("Status:"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// CHECK-004: from the commit that set `Status: Accepted`, every later
/// version (the working tree included) may differ only by `Status:
/// Superseded by NNNN`, unless a migration commit made the change. With
/// `[check] adr_baseline`, history starts at the baseline's version. Line
/// endings are not content: Git checks files out with CRLF under
/// `core.autocrlf`, so every version is compared with LF endings.
fn adr_immutable(ws: &Workspace, f: &mut Vec<Finding>) {
    let baseline = ws.config.adr_baseline.as_deref();
    if let Some(b) = baseline
        && git::git(
            &ws.root,
            &[
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("{b}^{{commit}}"),
            ],
        )
        .is_err()
    {
        f.push(finding(
            "CHECK-004",
            Severity::Error,
            "devkit.toml",
            0,
            format!("adr_baseline `{b}` is not a commit"),
        ));
        return;
    }
    for item in ws.items.iter().filter(|i| i.kind == Kind::Adr) {
        let path = slash(&item.path);
        let Ok(history) = git::file_history(&ws.root, &path, baseline) else {
            continue;
        };
        let start = baseline.and_then(|b| {
            Some((
                format!("baseline {b}"),
                false,
                lf(git::show(&ws.root, b, &path).ok()?),
            ))
        });
        let mut versions: Vec<(String, bool, String)> = start
            .into_iter()
            .chain(history.iter().filter_map(|c| {
                let text = lf(git::show(&ws.root, &c.hash, &path).ok()?);
                Some((
                    c.hash[..c.hash.len().min(7)].to_string(),
                    git::is_migration(&c.message),
                    text,
                ))
            }))
            .collect();
        if let Ok(now) = std::fs::read_to_string(ws.root.join(&item.path)).map(lf)
            && versions.last().is_some_and(|(.., last)| *last != now)
        {
            versions.push(("uncommitted changes".into(), false, now));
        }
        let Some(accepted) = versions
            .iter()
            .position(|(.., t)| status_line(t) == Some("Accepted"))
        else {
            continue;
        };
        for pair in versions[accepted..].windows(2) {
            let ((_, _, before), (by, migration, after)) = (&pair[0], &pair[1]);
            let superseded = status_line(after).is_some_and(|s| s.starts_with("Superseded by"));
            let allowed =
                *migration || (superseded && without_status(before) == without_status(after));
            if before != after && !allowed {
                f.push(finding(
                    "CHECK-004",
                    Severity::Error,
                    &path,
                    1,
                    format!(
                        "changed in {by} after it was accepted in {}; supersede it with a new ADR instead",
                        versions[accepted].0
                    ),
                ));
            }
        }
    }
}

fn lf(text: String) -> String {
    text.replace("\r\n", "\n")
}

/// CHECK-005
fn supersession(ws: &Workspace, f: &mut Vec<Finding>) {
    let status = |i: usize| adr_status(ws, &ws.items[i]).unwrap_or_default();
    let supersedes: Vec<(usize, usize, &crate::Relation)> = ws
        .relations
        .iter()
        .filter(|r| r.name == "supersedes")
        .filter_map(|r| match (&r.from, &r.to) {
            (End::Item(a), End::Item(b)) => Some((*a, *b, r)),
            _ => None,
        })
        .collect();
    for (a, b, r) in &supersedes {
        let want = format!("Superseded by {}", ws.items[*a].id);
        if status(*b) != want {
            f.push(finding(
                "CHECK-005",
                Severity::Error,
                &slash(&r.path),
                r.line,
                format!(
                    "{} supersedes {}, which should read `Status: {want}`",
                    ws.items[*a].id, ws.items[*b].id
                ),
            ));
        }
    }
    for (n, item) in ws
        .items
        .iter()
        .enumerate()
        .filter(|(_, i)| i.kind == Kind::Adr)
    {
        let s = status(n);
        let Some(by) = s.strip_prefix("Superseded by") else {
            continue;
        };
        let by = by.trim();
        let named = ws.indices(&item.system, by).unwrap_or_default();
        if !supersedes
            .iter()
            .any(|(a, b, _)| *b == n && named.contains(a))
        {
            f.push(at(
                "CHECK-005",
                Severity::Error,
                item,
                format!(
                    "reads `Superseded by {by}`, but {by} has no `Supersedes: {}` line",
                    item.id
                ),
            ));
        }
    }
}

/// CHECK-006
fn end_state(ws: &Workspace, f: &mut Vec<Finding>) {
    let files: BTreeSet<&Path> = ws
        .items
        .iter()
        .filter(|i| matches!(i.kind, Kind::Requirement | Kind::Design))
        .map(|i| i.path.as_path())
        .collect();
    let prefixes: BTreeSet<String> = ws
        .config
        .systems
        .iter()
        .map(|s| {
            ws.backlog_config(s)
                .unwrap_or_default()
                .task_prefix
                .to_lowercase()
                + "-"
        })
        .collect();
    let words: Vec<String> = ws
        .config
        .end_state_words
        .iter()
        .map(|w| w.to_lowercase())
        .collect();
    for path in files {
        let Ok(text) = std::fs::read_to_string(ws.root.join(path)) else {
            continue;
        };
        let mut fence = false;
        for (n, line) in text.lines().enumerate() {
            let t = line.trim_start();
            if t.starts_with("```") || t.starts_with("~~~") {
                fence = !fence;
                continue;
            }
            if fence {
                continue;
            }
            let prose = without_code_spans(line).to_lowercase();
            let mut found: Vec<String> = words
                .iter()
                .filter(|w| has_word(&prose, w, false))
                .map(|w| format!("`{w}`"))
                .collect();
            found.extend(
                prefixes
                    .iter()
                    .filter(|p| has_word(&prose, p, true))
                    .map(|p| format!("a ticket ID ({}n)", p.to_uppercase())),
            );
            if !found.is_empty() {
                f.push(finding(
                    "CHECK-006",
                    Severity::Warning,
                    &slash(path),
                    n + 1,
                    format!(
                        "{} describes a change; state the end state and keep history in the ticket or an ADR",
                        found.join(", ")
                    ),
                ));
            }
        }
    }
}

fn without_code_spans(line: &str) -> String {
    line.split('`').step_by(2).collect::<Vec<_>>().join(" ")
}

/// Whether `needle` occurs in `hay` as whole words; with `digits`, it must
/// be followed by a number (a ticket ID such as `task-12`).
fn has_word(hay: &str, needle: &str, digits: bool) -> bool {
    let b = hay.as_bytes();
    hay.match_indices(needle).any(|(i, _)| {
        let before = i == 0 || !b[i - 1].is_ascii_alphanumeric();
        let end = i + needle.len();
        let after = if digits {
            b.get(end).is_some_and(u8::is_ascii_digit)
        } else {
            b.get(end).is_none_or(|c| !c.is_ascii_alphanumeric())
        };
        before && after
    })
}

/// CHECK-007
fn unverified(ws: &Workspace, f: &mut Vec<Finding>) {
    for (n, item) in ws.items.iter().enumerate() {
        if item.req_status != Some(ReqStatus::Approved) {
            continue;
        }
        let verified = ws
            .relations
            .iter()
            .any(|r| r.name == "verifies" && r.to == End::Item(n));
        if !verified {
            f.push(at(
                "CHECK-007",
                Severity::Warning,
                item,
                format!("{} has no test naming it", item.id),
            ));
        }
    }
}

/// The path of the finding about a revision git does not know.
const NO_REVISION: &str = "git";

/// CHECK-008, through the same reference rules as the commit-msg hook.
fn commits(ws: &Workspace, rev: &str, f: &mut Vec<Finding>) {
    let commits = match git::commits_since(&ws.root, rev) {
        Ok(c) => c,
        Err(e) => {
            f.push(finding(
                "CHECK-008",
                Severity::Error,
                NO_REVISION,
                0,
                format!("cannot list commits after {rev}: {e}"),
            ));
            return;
        }
    };
    for c in commits {
        let at = format!("commit {}", &c.hash[..c.hash.len().min(7)]);
        let refs = commits::references(ws, &c.message, &c.files);
        for problem in refs.iter().filter_map(|r| r.problem.clone()) {
            f.push(finding("CHECK-008", Severity::Error, &at, 0, problem));
        }
        if !commits::has_task(ws, &refs) {
            let subject = c.message.lines().next().unwrap_or("");
            f.push(finding(
                "CHECK-008",
                Severity::Error,
                &at,
                0,
                format!("\"{subject}\" has no `Task:` trailer"),
            ));
        }
    }
}

/// CHECK-009
fn handover(ws: &Workspace, f: &mut Vec<Finding>) {
    for item in &ws.items {
        let (Kind::Ticket, Some(t)) = (item.kind, &item.ticket) else {
            continue;
        };
        let Some(status) = t.status.as_deref() else {
            continue;
        };
        if item.location == Location::Archived
            || !(status.eq_ignore_ascii_case("review") || status.eq_ignore_ascii_case("done"))
        {
            continue;
        }
        if !t.final_summary {
            f.push(at(
                "CHECK-009",
                Severity::Error,
                item,
                format!("{} is in {status} without a final summary", item.id),
            ));
        }
        if t.ac_done < t.ac_total {
            f.push(at(
                "CHECK-009",
                Severity::Error,
                item,
                format!(
                    "{} is in {status} with {} of {} acceptance criteria unchecked",
                    item.id,
                    t.ac_total - t.ac_done,
                    t.ac_total
                ),
            ));
        }
    }
}

/// CHECK-011
fn requirement_status(ws: &Workspace, f: &mut Vec<Finding>) {
    for item in &ws.items {
        let message = match &item.req_status {
            Some(ReqStatus::Other(s)) => {
                format!("{} has status `{s}`; use approved or future", item.id)
            }
            Some(ReqStatus::Missing) => {
                format!("{} has no `Status:` line; use approved or future", item.id)
            }
            _ => continue,
        };
        f.push(at("CHECK-011", Severity::Error, item, message));
    }
}

/// CHECK-010: files in a shape some migration rewrites.
fn outdated(ws: &Workspace, migrations: &[crate::migrate::Migration], f: &mut Vec<Finding>) {
    for (path, id) in crate::migrate::outdated(ws, migrations) {
        f.push(finding(
            "CHECK-010",
            Severity::Error,
            &slash(&path),
            0,
            format!("in the shape before migration {id}; run `devkit migrate`"),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_and_ticket_ids() {
        assert!(has_word("it no longer reads", "no longer", false));
        assert!(!has_word("snowfall", "now", false));
        assert!(has_word("see task-12.", "task-", true));
        assert!(!has_word("task-list", "task-", true));
        assert_eq!(without_code_spans("a `TASK-3` b"), "a   b");
    }
}
