//! Configuration edits (WEB-009): a system's statuses, labels and
//! milestones, and `devkit.toml`'s systems and relation types. Each edit is
//! refused when the result would not load or would change what existing
//! files mean.

use crate::backlog::ticket_file_name;
use crate::config::{self, Config};
use crate::item::{Item, Kind, Location};
use crate::relations::{self, RelationType};
use crate::tickets::{self, Saved};
use crate::workspace::Change;
use crate::yaml::double_quoted;
use crate::{BacklogConfig, SystemDecl, Workspace};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// The `config.yml` settings the web edits.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct BacklogSettings {
    pub statuses: Vec<String>,
    pub default_status: String,
    pub labels: Vec<String>,
}

/// A milestone as edited: an existing one by ID, a new one without.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Milestone {
    pub id: Option<String>,
    pub title: String,
}

/// A system as edited.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct System {
    pub name: String,
    pub path: String,
    pub tag: Option<String>,
    pub tests: Vec<String>,
}

/// Where `sys` keeps its Backlog.md files, relative to the root.
pub fn backlog_dir(_ws: &Workspace, sys: &SystemDecl) -> PathBuf {
    sys.locations.backlog.clone()
}

/// Tickets whose values must stay configured: active and completed ones.
fn live_tickets<'a>(ws: &'a Workspace, sys: &'a str) -> impl Iterator<Item = &'a Item> + 'a {
    ws.items_of(sys)
        .filter(|i| i.kind == Kind::Ticket && i.location != Location::Archived)
}

/// Trimmed, non-empty, unique ignoring case.
fn clean(what: &str, values: &[String]) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    for v in values.iter().map(|v| v.trim()) {
        if v.is_empty() {
            return Err(format!("a {what} is empty"));
        }
        if out.iter().any(|o| o.eq_ignore_ascii_case(v)) {
            return Err(format!("{what} `{v}` is listed twice"));
        }
        out.push(v.to_string());
    }
    Ok(out)
}

fn has(list: &[String], v: &str) -> bool {
    list.iter().any(|x| x.eq_ignore_ascii_case(v.trim()))
}

/// "TASK-3, TASK-7" for the tickets `pick` selects, if any.
fn users<'a>(tickets: impl Iterator<Item = &'a Item>) -> Option<String> {
    let ids: Vec<&str> = tickets.map(|i| i.id.as_str()).collect();
    (!ids.is_empty()).then(|| ids.join(", "))
}

/// The new text of `sys`'s `config.yml` (`text`, empty when there is none).
/// Only the keys whose value changes are rewritten.
pub fn backlog(
    ws: &Workspace,
    sys: &SystemDecl,
    text: &str,
    new: &BacklogSettings,
) -> Result<String, String> {
    let old = BacklogConfig::parse(text)?;
    let statuses = clean("status", &new.statuses)?;
    let labels = clean("label", &new.labels)?;
    if statuses.is_empty() {
        return Err("at least one status is needed".into());
    }
    let default = statuses
        .iter()
        .find(|s| s.eq_ignore_ascii_case(new.default_status.trim()))
        .ok_or_else(|| {
            format!(
                "the default status `{}` is not one of the statuses",
                new.default_status.trim()
            )
        })?
        .clone();
    let tickets: Vec<&Item> = live_tickets(ws, &sys.name).collect();
    let fields = |i: &&Item| i.ticket.clone().unwrap_or_default();
    for s in old.statuses.iter().filter(|s| !has(&statuses, s)) {
        let used = tickets
            .iter()
            .filter(|i| fields(i).status.is_some_and(|t| t.eq_ignore_ascii_case(s)));
        if let Some(ids) = users(used.copied()) {
            return Err(format!("`{s}` is used by {ids}; move them first"));
        }
    }
    for l in old.labels.iter().filter(|l| !has(&labels, l)) {
        let used = tickets.iter().filter(|i| has(&fields(i).labels, l));
        if let Some(ids) = users(used.copied()) {
            return Err(format!(
                "label `{l}` is used by {ids}; remove it from them first"
            ));
        }
    }
    let mut out = text.to_string();
    if statuses != old.statuses {
        out = set_key(&out, "statuses", &flow_list(&statuses));
    }
    if default != old.default_status {
        out = set_key(&out, "default_status", &double_quoted(&default));
    }
    if labels != old.labels {
        out = set_key(&out, "labels", &flow_list(&labels));
    }
    Ok(out)
}

/// `["a", "b"]`, as Backlog.md writes lists in `config.yml`.
fn flow_list(values: &[String]) -> String {
    let items: Vec<String> = values.iter().map(|v| double_quoted(v)).collect();
    format!("[{}]", items.join(", "))
}

/// `text` with the top-level `key` set to `value`: its line, and any
/// indented or `-` lines continuing it, replaced; appended when absent.
fn set_key(text: &str, key: &str, value: &str) -> String {
    let line = format!("{key}: {value}\n");
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let is_key = |l: &str| {
        l.strip_prefix(key)
            .is_some_and(|r| r.trim_start().starts_with(':'))
    };
    let Some(at) = lines.iter().position(|l| is_key(l)) else {
        let sep = if text.is_empty() || text.ends_with('\n') {
            ""
        } else {
            "\n"
        };
        return format!("{text}{sep}{line}");
    };
    let end = at
        + 1
        + lines[at + 1..]
            .iter()
            .take_while(|l| l.starts_with([' ', '\t', '-']))
            .count();
    let mut out: String = lines[..at].concat();
    out.push_str(&line);
    out.push_str(&lines[end..].concat());
    out
}

/// The file changes that make `sys`'s active milestones `new`: titles
/// edited by ID, new ones created with the next `m-N`, missing ones moved to
/// `backlog/archive/milestones`.
pub fn milestones(
    ws: &Workspace,
    sys: &SystemDecl,
    new: &[Milestone],
) -> Result<Vec<Change>, String> {
    let all: Vec<&Item> = ws
        .items_of(&sys.name)
        .filter(|i| i.kind == Kind::Milestone)
        .collect();
    let active: Vec<&Item> = all
        .iter()
        .copied()
        .filter(|i| i.location == Location::Active)
        .collect();
    // Milestones are told apart by ID here, so a change could hit the wrong one.
    for (n, i) in active.iter().enumerate() {
        if let Some(o) = active[..n]
            .iter()
            .find(|o| o.id.eq_ignore_ascii_case(&i.id))
        {
            return Err(format!(
                "{} and {} are both milestone `{}`; give one of them another ID first",
                slash(&o.path),
                slash(&i.path),
                i.id
            ));
        }
    }
    let titles: Vec<String> = new.iter().map(|m| m.title.clone()).collect();
    clean("milestone title", &titles)?;
    for m in new.iter().filter_map(|m| m.id.as_deref()) {
        if !active.iter().any(|i| i.id.eq_ignore_ascii_case(m)) {
            return Err(format!("no active milestone `{m}`"));
        }
    }
    // A ticket's milestone names one by ID or title; it must keep naming one. Archiving one
    // leaves the finished tickets that name it alone (WEB-009).
    let archiving = active.iter().any(|i| {
        !new.iter().any(|m| {
            m.id.as_deref()
                .is_some_and(|id| id.eq_ignore_ascii_case(&i.id))
        })
    });
    let done = match archiving {
        true => ws.done_status(&sys.name).map_err(|e| e.to_string())?,
        false => None,
    };
    let finished = |t: &Item| {
        let status = t.ticket.as_ref().and_then(|f| f.status.as_deref());
        status
            .zip(done.as_deref())
            .is_some_and(|(s, d)| s.trim().eq_ignore_ascii_case(d.trim()))
    };
    let named = |id: &str, title: &str, v: &str| {
        id.eq_ignore_ascii_case(v.trim()) || title.eq_ignore_ascii_case(v.trim())
    };
    for i in &active {
        let kept = new.iter().find(|m| {
            m.id.as_deref()
                .is_some_and(|id| id.eq_ignore_ascii_case(&i.id))
        });
        let used = live_tickets(ws, &sys.name).filter(|t| {
            t.ticket
                .as_ref()
                .and_then(|f| f.milestone.as_deref())
                .is_some_and(|v| {
                    named(&i.id, &i.title, v)
                        && !kept.is_some_and(|k| named(&i.id, k.title.trim(), v))
                })
                && (kept.is_some() || !finished(t))
        });
        if let Some(ids) = users(used) {
            let what = if kept.is_some() {
                "renamed while they name it"
            } else {
                "archived while unfinished tickets name it"
            };
            return Err(format!(
                "milestone `{}` is used by {ids}; it cannot be {what}",
                i.id
            ));
        }
    }
    let read = |i: &Item| {
        std::fs::read_to_string(ws.root.join(&i.path))
            .map_err(|e| format!("{}: {e}", i.path.display()))
    };
    let dir = backlog_dir(ws, sys);
    let mut changes = Vec::new();
    for i in &active {
        let src = read(i)?;
        match new.iter().find(|m| {
            m.id.as_deref()
                .is_some_and(|id| id.eq_ignore_ascii_case(&i.id))
        }) {
            Some(m) if m.title.trim() != i.title => changes.push(Change {
                path: i.path.clone(),
                expected: Some(src.clone()),
                text: Some(set_title(&src, m.title.trim())),
            }),
            Some(_) => {}
            None => {
                let name = i.path.file_name().ok_or("a milestone has no file name")?;
                changes.push(Change {
                    path: i.path.clone(),
                    expected: Some(src.clone()),
                    text: None,
                });
                changes.push(Change {
                    path: dir.join("archive/milestones").join(name),
                    expected: None,
                    text: Some(src),
                });
            }
        }
    }
    let first = all
        .iter()
        .filter_map(|i| i.id.to_lowercase().strip_prefix("m-")?.parse::<u64>().ok())
        .max()
        .map_or(0, |n| n + 1);
    for (next, m) in (first..).zip(new.iter().filter(|m| m.id.is_none())) {
        let (id, title) = (format!("m-{next}"), m.title.trim());
        changes.push(Change {
            path: dir
                .join("milestones")
                .join(ticket_file_name(&id, &title.to_lowercase())),
            expected: None,
            text: Some(format!(
                "---\nid: {id}\ntitle: {}\n---\n\n## Description\n\nMilestone: {title}\n",
                double_quoted(title)
            )),
        });
    }
    Ok(changes)
}

/// `system`'s active milestones in ID order.
pub fn active_milestones<'a>(ws: &'a Workspace, system: &'a str) -> Vec<&'a Item> {
    let mut m: Vec<&Item> = ws
        .items_of(system)
        .filter(|i| i.kind == Kind::Milestone && i.location == Location::Active)
        .collect();
    m.sort_by_key(|i| tickets::order(i));
    m
}

/// `system`'s active milestones, each with how many of the active and
/// completed tickets that name it, by ID or title, have the last status and
/// how many there are (CLI-013). A ticket counts for the first milestone it
/// names, as in the planning view (WEB-011).
pub fn milestone_progress<'a>(
    ws: &'a Workspace,
    system: &'a str,
) -> crate::Result<Vec<(&'a Item, (usize, usize))>> {
    let done = ws.done_status(system)?.unwrap_or_default();
    let same = |a: &str, b: &str| a.trim().eq_ignore_ascii_case(b.trim());
    let mut out: Vec<(&Item, (usize, usize))> = active_milestones(ws, system)
        .into_iter()
        .map(|m| (m, (0, 0)))
        .collect();
    for t in live_tickets(ws, system).filter_map(|i| i.ticket.as_ref()) {
        let Some(value) = t.milestone.as_deref() else {
            continue;
        };
        let named = out
            .iter_mut()
            .find(|(m, _)| same(value, &m.id) || same(value, &m.title));
        if let Some((_, (finished, all))) = named {
            *all += 1;
            *finished += usize::from(t.status.as_deref().is_some_and(|s| same(s, &done)));
        }
    }
    Ok(out)
}

/// The active milestones as they are, for an edit that adds or removes one.
fn active_list(ws: &Workspace, sys: &SystemDecl) -> Vec<Milestone> {
    ws.items_of(&sys.name)
        .filter(|i| i.kind == Kind::Milestone && i.location == Location::Active)
        .map(|i| Milestone {
            id: Some(i.id.clone()),
            title: i.title.clone(),
        })
        .collect()
}

/// Why a save did not happen: the change is not allowed, or the files could
/// not be written (one changed on disk, say).
#[derive(Debug, thiserror::Error)]
pub enum SaveError {
    #[error("{0}")]
    Refused(String),
    #[error(transparent)]
    Write(#[from] crate::Error),
}

impl From<String> for SaveError {
    fn from(why: String) -> Self {
        Self::Refused(why)
    }
}

/// Adds an active milestone titled `title` (WEB-011) and returns its ID. This
/// and the saves below write and commit as ticket changes are (WEB-018, ADR
/// 0033).
pub fn add_milestone(
    ws: &Workspace,
    sys: &SystemDecl,
    title: &str,
) -> Result<(String, Saved), SaveError> {
    let mut list = active_list(ws, sys);
    list.push(Milestone {
        id: None,
        title: title.into(),
    });
    let changes = milestones(ws, sys, &list)?;
    // The new file's name starts with the ID it was given.
    let name = changes.last().and_then(|c| c.path.file_name());
    let name = name.unwrap_or_default().to_string_lossy();
    let id = name.split(' ').next().unwrap_or_default().to_string();
    let saved = tickets::save_many(ws, sys, &changes, &format!("add milestone {id}"), &[])?;
    Ok((id, saved))
}

/// Closes milestone `id`: its file moves to `backlog/archive/milestones`,
/// refused while unfinished tickets name it (WEB-011). Its tickets keep
/// their `milestone` value. With `before`, the text of the file a person was
/// asked about, it is refused when the file holds something else by now.
pub fn close_milestone(
    ws: &Workspace,
    sys: &SystemDecl,
    id: &str,
    before: Option<&str>,
) -> Result<Saved, SaveError> {
    let mut list = active_list(ws, sys);
    let at = list
        .iter()
        .position(|m| m.id.as_deref().is_some_and(|i| i.eq_ignore_ascii_case(id)))
        .ok_or_else(|| format!("no active milestone `{id}`"))?;
    let id = list.remove(at).id.unwrap_or_default();
    let mut changes = milestones(ws, sys, &list)?;
    if let Some(before) = before {
        for c in changes.iter_mut().filter(|c| c.expected.is_some()) {
            c.expected = Some(before.into());
        }
    }
    let what = format!("close milestone {id}");
    Ok(tickets::save_many(ws, sys, &changes, &what, &[])?)
}

/// Gives milestone `id`, whose file held `before`, the title `title`; refused
/// while tickets name it by the title it has (WEB-009), and when the file
/// holds something else by now.
pub fn rename_milestone(
    ws: &Workspace,
    sys: &SystemDecl,
    id: &str,
    before: &str,
    title: &str,
) -> Result<Saved, SaveError> {
    let mut list = active_list(ws, sys);
    let m = list
        .iter_mut()
        .find(|m| m.id.as_deref().is_some_and(|i| i.eq_ignore_ascii_case(id)))
        .ok_or_else(|| format!("no active milestone `{id}`"))?;
    m.title = title.into();
    let mut changes = milestones(ws, sys, &list)?;
    for c in &mut changes {
        c.expected = Some(before.into());
    }
    let what = format!("update milestone {id}");
    Ok(tickets::save_many(ws, sys, &changes, &what, &[])?)
}

/// Makes `sys`'s active milestones `new` (WEB-009); see `milestones`.
pub fn save_milestones(
    ws: &Workspace,
    sys: &SystemDecl,
    new: &[Milestone],
) -> Result<Saved, SaveError> {
    let changes = milestones(ws, sys, new)?;
    let what = "update milestones";
    Ok(tickets::save_many(ws, sys, &changes, what, &[])?)
}

/// `sys`'s `config.yml`, relative to the root.
pub fn config_yml(ws: &Workspace, sys: &SystemDecl) -> PathBuf {
    backlog_dir(ws, sys).join("config.yml")
}

/// Saves `new` in `sys`'s `config.yml`, whose text was `text` (empty when
/// there is no file) (WEB-009).
pub fn save_backlog(
    ws: &Workspace,
    sys: &SystemDecl,
    text: &str,
    new: &BacklogSettings,
) -> Result<Saved, SaveError> {
    let out = backlog(ws, sys, text, new)?;
    save_file(ws, sys, config_yml(ws, sys), text, out, "update settings")
}

/// Saves the systems and relation types in `devkit.toml`, whose text was
/// `text` (WEB-009). The file belongs to no system, so the first declared
/// one's `auto_commit` decides.
pub fn save_devkit(
    ws: &Workspace,
    text: &str,
    systems: &[System],
    relations: &[RelationType],
) -> Result<Saved, SaveError> {
    let out = devkit(ws, text, systems, relations)?;
    let path = PathBuf::from(config::FILE_NAME);
    let first = &ws.config.systems[0];
    save_file(ws, first, path, text, out, "update devkit.toml")
}

fn save_file(
    ws: &Workspace,
    sys: &SystemDecl,
    path: PathBuf,
    old: &str,
    new: String,
    what: &str,
) -> Result<Saved, SaveError> {
    if new == old {
        return Ok(Saved::default());
    }
    // Text was read, so the file must still be there and hold it.
    let existed = !old.is_empty() || ws.root.join(&path).is_file();
    let change = Change {
        expected: existed.then(|| old.to_string()),
        path,
        text: Some(new),
    };
    Ok(tickets::save_many(ws, sys, &[change], what, &[])?)
}

/// `src` with its frontmatter `title:` line set to `title`.
fn set_title(src: &str, title: &str) -> String {
    let mut out = String::new();
    let mut done = false;
    for (n, line) in src.split_inclusive('\n').enumerate() {
        if !done && n > 0 && line.starts_with("title:") {
            out.push_str(&format!("title: {}\n", double_quoted(title)));
            done = true;
        } else {
            if n > 0 && line.trim_end() == "---" {
                done = true;
            }
            out.push_str(line);
        }
    }
    out
}

/// The new text of `devkit.toml` (`text`) with `systems` and the relation
/// types `relations` (built-in ones included; only those differing from the
/// built-in are written).
pub fn devkit(
    ws: &Workspace,
    text: &str,
    systems: &[System],
    relations: &[RelationType],
) -> Result<String, String> {
    use toml_edit::{Array, ArrayOfTables, DocumentMut, Item as T, Table, value};
    let mut doc: DocumentMut = text.parse().map_err(|e| format!("devkit.toml: {e}"))?;
    for s in systems {
        if let Some(tag) = s.tag.as_deref().filter(|t| !t.trim().is_empty())
            && !tag.contains("{version}")
        {
            return Err(format!(
                "the tag pattern `{tag}` of `{}` has no {{version}}",
                s.name
            ));
        }
    }
    let strings = |v: &[String]| {
        let mut a = Array::new();
        for s in v {
            a.push(s.trim());
        }
        a
    };
    // Existing system tables are edited in place, so their comments stay.
    let old: Vec<Table> = doc
        .get("system")
        .and_then(T::as_array_of_tables)
        .map(|a| a.iter().cloned().collect())
        .unwrap_or_default();
    let mut tables = ArrayOfTables::new();
    for s in systems {
        let decl = ws.config.systems.iter().find(|d| d.name == s.name);
        let mut t = old
            .iter()
            .find(|t| t.get("name").and_then(T::as_str) == Some(&s.name))
            .cloned()
            .unwrap_or_default();
        t["name"] = value(s.name.trim());
        if decl.is_none_or(|d| config::normalise(&s.path) != Some(d.path.clone())) {
            t["path"] = value(s.path.trim());
        }
        match s.tag.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
            Some(tag) => {
                if decl.is_none_or(|d| d.tag.as_deref() != Some(tag)) {
                    t["tag"] = value(tag);
                }
            }
            None => {
                t.remove("tag");
            }
        }
        let tests: Vec<String> = s.tests.iter().map(|t| t.trim().to_string()).collect();
        if decl.is_none_or(|d| d.tests != tests) {
            t["tests"] = value(strings(&tests));
        }
        tables.push(t);
    }
    doc["system"] = T::ArrayOfTables(tables);
    let defaults = relations::default_types();
    let configured: Vec<&RelationType> =
        relations.iter().filter(|r| !defaults.contains(r)).collect();
    let current: Vec<RelationType> = ws
        .config
        .relations
        .iter()
        .filter(|r| !defaults.contains(r))
        .cloned()
        .collect();
    if configured.iter().copied().cloned().collect::<Vec<_>>() != current {
        let mut tables = ArrayOfTables::new();
        for r in &configured {
            let mut t = Table::new();
            t["name"] = value(r.name.trim());
            t["reverse"] = value(r.reverse.trim());
            t["from"] = value(strings(&r.from));
            t["to"] = value(strings(&r.to));
            tables.push(t);
        }
        if tables.is_empty() {
            doc.remove("relation");
        } else {
            doc["relation"] = T::ArrayOfTables(tables);
        }
    }
    let out = doc.to_string();
    let config = Config::parse(&out).map_err(|e| e.to_string())?;
    same_meaning(ws, config)?;
    Ok(out)
}

/// Refuses a configuration under which an existing item would belong to
/// another system or none, or a relation would no longer be read. Test
/// files come and go with their patterns, so they are exempt.
// ponytail: reads every file again; use the index's records when repositories outgrow it.
fn same_meaning(ws: &Workspace, config: Config) -> Result<(), String> {
    let root = ws.root.clone();
    let records = Workspace::sources(&root, &config)
        .iter()
        .map(|s| Workspace::parse(&root, &config, s))
        .collect();
    let new = Workspace::assemble(root, config, records);
    for i in ws.items.iter().filter(|i| i.kind != Kind::Test) {
        let now = new
            .items
            .iter()
            .find(|n| n.kind == i.kind && n.path == i.path && n.id == i.id);
        match now {
            Some(n) if n.system == i.system => {}
            Some(n) => {
                return Err(format!(
                    "{} ({}) would move from system `{}` to `{}`",
                    i.id,
                    slash(&i.path),
                    i.system,
                    n.system
                ));
            }
            None => {
                return Err(format!(
                    "{} ({}) would no longer belong to a system",
                    i.id,
                    slash(&i.path)
                ));
            }
        }
    }
    let tests: BTreeSet<&PathBuf> = ws
        .items
        .iter()
        .filter(|i| i.kind == Kind::Test)
        .map(|i| &i.path)
        .collect();
    let read: BTreeSet<(&str, &PathBuf, usize)> = new
        .relations
        .iter()
        .map(|r| (r.name.as_str(), &r.path, r.line))
        .collect();
    if let Some(r) = ws
        .relations
        .iter()
        .filter(|r| !tests.contains(&r.path))
        .find(|r| !read.contains(&(r.name.as_str(), &r.path, r.line)))
    {
        return Err(format!(
            "the `{}` relation in {} line {} would no longer be read",
            r.name,
            slash(&r.path),
            r.line
        ));
    }
    Ok(())
}

fn slash(p: &std::path::Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_key_rewrites_one_key() {
        let t = "a: 1\nstatuses: [\"x\"]\nb: 2\n";
        assert_eq!(
            set_key(t, "statuses", "[\"y\"]"),
            "a: 1\nstatuses: [\"y\"]\nb: 2\n"
        );
        let block = "statuses:\n  - x\n  - y\nb: 2\n";
        assert_eq!(set_key(block, "statuses", "[]"), "statuses: []\nb: 2\n");
        assert_eq!(set_key("a: 1", "labels", "[]"), "a: 1\nlabels: []\n");
        assert_eq!(set_key("", "labels", "[]"), "labels: []\n");
        assert_eq!(
            set_key("statuses_x: 1\n", "statuses", "[]"),
            "statuses_x: 1\nstatuses: []\n"
        );
    }

    #[test]
    fn set_title_edits_the_frontmatter_only() {
        let src = "---\nid: m-1\ntitle: \"Old\"\n---\n\ntitle: body\n";
        assert_eq!(
            set_title(src, "New \"one\""),
            "---\nid: m-1\ntitle: \"New \\\"one\\\"\"\n---\n\ntitle: body\n"
        );
    }

    #[test]
    fn lists_are_cleaned() {
        assert_eq!(clean("status", &[" a ".into()]), Ok(vec!["a".into()]));
        assert!(clean("status", &["a".into(), "A".into()]).is_err());
        assert!(clean("status", &[" ".into()]).is_err());
    }
}
