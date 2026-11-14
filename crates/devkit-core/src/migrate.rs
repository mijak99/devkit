//! Schema versions and migrations (MIGR-001..005, ADR 0007).
//!
//! A migration recognises a file in the shape before its schema and
//! rewrites it. Every migration runs on every file, whatever `schema` says,
//! so files merged from older branches are found and fixed too.

use crate::config;
use crate::workspace::{Change, Source, Workspace};
use std::fs;
use std::path::PathBuf;

/// One schema change: `number` is the schema it brings files to.
#[derive(Debug, Clone, Copy)]
pub struct Migration {
    pub number: u32,
    pub name: &'static str,
    /// The file rewritten to the new shape, or `None` when `text` is not in
    /// the old shape. Must return `None` for its own output (MIGR-003).
    pub rewrite: fn(Source, &str) -> Option<String>,
}

impl Migration {
    /// `0002-name`, as written in `Migration:` trailers and messages.
    pub fn id(&self) -> String {
        format!("{:04}-{}", self.number, self.name)
    }
}

/// The migrations of this binary, in order; the n-th brings files to
/// schema n + 2.
pub const MIGRATIONS: &[Migration] = &[];

/// The schema this binary writes.
pub const SCHEMA: u32 = schema_of(MIGRATIONS);

/// The schema `migrations` bring a repository to.
pub const fn schema_of(migrations: &[Migration]) -> u32 {
    1 + migrations.len() as u32
}

/// What `migrate` would change.
#[derive(Debug, Clone, Default)]
pub struct Plan {
    /// Each file to rewrite, `devkit.toml` last when `schema` is raised.
    pub changes: Vec<Change>,
    /// The IDs of the migrations that change a file or are pending by
    /// schema, in order.
    pub applied: Vec<String>,
    /// The schema raised from and to.
    pub raised: Option<(u32, u32)>,
}

/// The migrations `migrations` would apply to `ws`. Refuses a repository
/// whose schema is newer than they reach (MIGR-002).
pub fn plan(ws: &Workspace, migrations: &[Migration]) -> Result<Plan, String> {
    let target = schema_of(migrations);
    let declared = ws.config.schema;
    if declared > target {
        return Err(newer(declared, target));
    }
    let mut plan = Plan::default();
    let mut used = vec![false; migrations.len()];
    for f in Workspace::sources(&ws.root, &ws.config) {
        if f.source == Source::Test {
            continue;
        }
        let Ok(old) = fs::read_to_string(ws.root.join(&f.path)) else {
            continue;
        };
        let mut text = old.clone();
        for (n, m) in migrations.iter().enumerate() {
            if let Some(new) = (m.rewrite)(f.source, &text) {
                text = new;
                used[n] = true;
            }
        }
        if text != old {
            plan.changes.push(Change {
                path: f.path,
                expected: Some(old),
                text: Some(text),
            });
        }
    }
    if declared < target {
        let path = PathBuf::from(config::FILE_NAME);
        let old =
            fs::read_to_string(ws.root.join(&path)).map_err(|e| format!("devkit.toml: {e}"))?;
        let mut doc: toml_edit::DocumentMut =
            old.parse().map_err(|e| format!("devkit.toml: {e}"))?;
        doc["schema"] = toml_edit::value(i64::from(target));
        plan.changes.push(Change {
            path,
            expected: Some(old),
            text: Some(doc.to_string()),
        });
        plan.raised = Some((declared, target));
    }
    plan.applied = migrations
        .iter()
        .zip(used)
        .filter(|(m, used)| *used || m.number > declared)
        .map(|(m, _)| m.id())
        .collect();
    Ok(plan)
}

/// The message refusing writes to a repository of schema `declared`.
pub fn newer(declared: u32, supported: u32) -> String {
    format!(
        "devkit.toml declares schema {declared} but this devkit supports schema {supported}; \
         install a devkit that supports schema {declared} to change files here"
    )
}

impl Plan {
    /// The commit message, with a `Migration:` trailer naming each
    /// migration applied (MIGR-004).
    pub fn message(&self) -> String {
        let subject = match self.raised {
            Some((_, to)) => format!("chore: migrate to schema {to}"),
            None => "chore: migrate files to the current schema".into(),
        };
        format!("{subject}\n\nMigration: {}\n", self.applied.join(", "))
    }

    /// The changes as a unified diff, one hunk per file.
    // ponytail: one hunk spanning first to last changed line; a real LCS diff if migrations ever make scattered edits in long files.
    pub fn diff(&self) -> String {
        let mut out = String::new();
        for c in &self.changes {
            let old: Vec<&str> = c.expected.as_deref().unwrap_or("").lines().collect();
            let new: Vec<&str> = c.text.as_deref().unwrap_or("").lines().collect();
            let pre = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
            let post = old[pre..]
                .iter()
                .rev()
                .zip(new[pre..].iter().rev())
                .take_while(|(a, b)| a == b)
                .count();
            let (o, n) = (&old[pre..old.len() - post], &new[pre..new.len() - post]);
            let path = c.path.to_string_lossy().replace('\\', "/");
            out += &format!("--- a/{path}\n+++ b/{path}\n");
            out += &format!("@@ -{},{} +{},{} @@\n", pre + 1, o.len(), pre + 1, n.len());
            for l in o {
                out += &format!("-{l}\n");
            }
            for l in n {
                out += &format!("+{l}\n");
            }
        }
        out
    }
}

/// Files in the shape before one of `migrations`, with the migration that
/// updates each (CHECK-010).
pub fn outdated(ws: &Workspace, migrations: &[Migration]) -> Vec<(PathBuf, String)> {
    let mut out = Vec::new();
    for f in Workspace::sources(&ws.root, &ws.config) {
        if f.source == Source::Test {
            continue;
        }
        let Ok(text) = fs::read_to_string(ws.root.join(&f.path)) else {
            continue;
        };
        if let Some(m) = migrations
            .iter()
            .find(|m| (m.rewrite)(f.source, &text).is_some())
        {
            out.push((f.path, m.id()));
        }
    }
    out
}

/// Writes `plan` as one operation and, in a git repository, commits the
/// files it changed with `plan.message()`. Returns whether it committed.
pub fn apply(ws: &Workspace, plan: &Plan) -> Result<bool, String> {
    if plan.changes.is_empty() {
        return Ok(false);
    }
    // `plan` already checked the schema against its own migrations, which
    // may reach further than this binary's `SCHEMA` when tests supply them.
    ws.write_all_failing_at(&plan.changes, None)
        .map_err(|e| format!("{e}; nothing written"))?;
    if !crate::git::is_repository(&ws.root) {
        return Ok(false);
    }
    let paths: Vec<String> = plan
        .changes
        .iter()
        .map(|c| c.path.to_string_lossy().replace('\\', "/"))
        .collect();
    let mut add = vec!["add", "--"];
    add.extend(paths.iter().map(String::as_str));
    crate::git::git(&ws.root, &add)?;
    let message = plan.message();
    let mut commit = vec!["commit", "-q", "-m", &message, "--"];
    commit.extend(paths.iter().map(String::as_str));
    crate::git::git(&ws.root, &commit)?;
    Ok(true)
}
