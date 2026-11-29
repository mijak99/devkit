//! Releases: planned content from milestones, shipped content from the
//! commits in a system's tag range, and composite release files
//! (REL-001..006, REL-008).

use crate::config::SystemDecl;
use crate::item::Kind;
use crate::{Workspace, commits, git};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The class labels release notes group by, in their order.
pub const CLASSES: &[&str] = &[
    "feat", "fix", "perf", "refactor", "docs", "test", "build", "ci", "chore",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub system: String,
    pub version: String,
    /// The tag `version` takes under the system's pattern (REL-001).
    pub tag: String,
    /// Whether that tag exists; if not, the release runs to `HEAD`.
    pub tagged: bool,
    /// The highest earlier release tag of the system, where the range starts.
    pub previous: Option<String>,
    /// The commits in the range that change the system's files outside the
    /// Backlog.md folders (REL-003).
    pub commits: Vec<Shipped>,
    /// Done tickets those commits name, with the requirements the commits
    /// name or change.
    pub shipped: BTreeMap<usize, BTreeSet<usize>>,
    /// As `shipped`, for the named tickets that are not done (REL-008).
    pub partial: BTreeMap<usize, BTreeSet<usize>>,
    /// Tickets of the system assigned to the release's milestone (REL-002).
    pub planned: BTreeSet<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shipped {
    pub hash: String,
    pub subject: String,
    pub tickets: Vec<usize>,
}

/// The system's `tag` pattern, which must hold `{version}` (REL-001).
fn pattern<'a>(ws: &'a Workspace, system: &str) -> Result<&'a str, String> {
    let sys = ws
        .system(system)
        .ok_or_else(|| format!("unknown system `{system}`"))?;
    let pattern = sys
        .tag
        .as_deref()
        .ok_or_else(|| format!("system `{system}` has no `tag` pattern in devkit.toml"))?;
    if !pattern.contains("{version}") {
        return Err(format!(
            "the tag pattern `{pattern}` of `{system}` has no {{version}}"
        ));
    }
    Ok(pattern)
}

/// The versions of the tags following `pattern`, newest first.
fn tagged_versions(ws: &Workspace, pattern: &str) -> Result<Vec<String>, String> {
    let tags = git::git(&ws.root, &["tag", "--list"])?;
    let mut v: Vec<String> = tags
        .lines()
        .filter_map(|t| version_of(pattern, t.trim()))
        .map(String::from)
        .collect();
    v.sort_by(|a, b| compare(b, a));
    Ok(v)
}

/// The system's released versions: its tags under its pattern, newest first.
pub fn versions(ws: &Workspace, system: &str) -> Result<Vec<String>, String> {
    tagged_versions(ws, pattern(ws, system)?)
}

/// The release `version` of `system`. Planned tickets are those whose
/// milestone is, by ID or title, the version or the tag, or `milestone`
/// when given.
pub fn release(
    ws: &Workspace,
    system: &str,
    version: &str,
    milestone: Option<&str>,
) -> Result<Release, String> {
    let pattern = pattern(ws, system)?;
    let tag = pattern.replace("{version}", version);
    let mut versions = tagged_versions(ws, pattern)?;
    let tagged = versions.iter().any(|v| v == version);
    versions.retain(|v| compare(v, version) == Ordering::Less);
    let previous = versions.first().map(|v| pattern.replace("{version}", v));
    let end = if tagged {
        tag.clone()
    } else {
        "HEAD".to_string()
    };
    let range = previous
        .as_ref()
        .map_or(end.clone(), |p| format!("{p}..{end}"));

    let mut out = Release {
        system: system.to_string(),
        version: version.to_string(),
        tag: tag.clone(),
        tagged,
        previous,
        commits: Vec::new(),
        shipped: BTreeMap::new(),
        partial: BTreeMap::new(),
        planned: BTreeSet::new(),
    };
    for c in git::log(&ws.root, &range)? {
        if !c.files.iter().any(|f| counts(ws, system, Path::new(f))) {
            continue;
        }
        let refs = commits::references(ws, &c.message, &c.files);
        let targets: Vec<usize> = refs
            .iter()
            .flat_map(|r| r.targets.iter().copied())
            .collect();
        let tickets: Vec<usize> = targets
            .iter()
            .copied()
            .filter(|t| ws.items[*t].kind == Kind::Ticket)
            .collect();
        let mut reqs: BTreeSet<usize> = targets
            .iter()
            .copied()
            .filter(|t| ws.items[*t].kind == Kind::Requirement)
            .collect();
        if !tickets.is_empty() {
            reqs.extend(
                ws.changed_documents(&c.hash, &c.files)
                    .into_iter()
                    .filter(|d| ws.items[*d].kind == Kind::Requirement),
            );
        }
        for t in &tickets {
            out.shipped
                .entry(*t)
                .or_default()
                .extend(reqs.iter().copied());
        }
        out.commits.push(Shipped {
            hash: c.hash[..c.hash.len().min(7)].to_string(),
            subject: c.message.lines().next().unwrap_or("").to_string(),
            tickets,
        });
    }

    let mut done: BTreeMap<&str, Option<String>> = BTreeMap::new();
    for t in out.shipped.keys().copied().collect::<Vec<_>>() {
        let item = &ws.items[t];
        let last = match done.get(item.system.as_str()) {
            Some(last) => last.clone(),
            None => {
                let last = ws.done_status(&item.system).map_err(|e| e.to_string())?;
                done.insert(&item.system, last.clone());
                last
            }
        };
        let status = item.ticket.as_ref().and_then(|t| t.status.as_deref());
        let is_done = status
            .zip(last)
            .is_some_and(|(s, l)| s.eq_ignore_ascii_case(&l));
        if !is_done && let Some(reqs) = out.shipped.remove(&t) {
            out.partial.insert(t, reqs);
        }
    }

    let names: Vec<&str> = milestone.map_or(vec![version, tag.as_str()], |m| vec![m]);
    let named = |m: &str| names.iter().any(|n| n.eq_ignore_ascii_case(m.trim()));
    let milestones: Vec<&crate::Item> = ws
        .items_of(system)
        .filter(|i| i.kind == Kind::Milestone)
        .collect();
    for (n, item) in ws.items.iter().enumerate() {
        let Some(m) = item.ticket.as_ref().and_then(|t| t.milestone.as_deref()) else {
            continue;
        };
        // A ticket names its milestone item by ID or by title.
        let by_item = milestones.iter().any(|ms| {
            (ms.id.eq_ignore_ascii_case(m.trim()) || ms.title.eq_ignore_ascii_case(m.trim()))
                && (named(&ms.id) || named(&ms.title))
        });
        if item.system == system && item.kind == Kind::Ticket && (named(m) || by_item) {
            out.planned.insert(n);
        }
    }
    Ok(out)
}

impl Release {
    /// REL-004: shipped tickets by class label, in `CLASSES` order then
    /// `other`, each group in ID order; empty groups left out.
    pub fn groups(&self, ws: &Workspace) -> Vec<(&'static str, Vec<usize>)> {
        CLASSES
            .iter()
            .copied()
            .chain(["other"])
            .map(|c| {
                let of_class = self.shipped.keys().copied().filter(|t| class(ws, *t) == c);
                (c, by_id(ws, of_class))
            })
            .filter(|(_, t)| !t.is_empty())
            .collect()
    }

    /// REL-005: planned tickets not shipped, and shipped tickets not
    /// planned, each in ID order.
    pub fn diff(&self, ws: &Workspace) -> (Vec<usize>, Vec<usize>) {
        let missing = self.planned.iter().copied();
        let extra = self.shipped.keys().copied();
        (
            by_id(ws, missing.filter(|t| !self.shipped.contains_key(t))),
            by_id(ws, extra.filter(|t| !self.planned.contains(t))),
        )
    }
}

/// Whether changing `path` puts a commit in `system`'s release: the system
/// owns it and it is in no Backlog.md folder.
fn counts(ws: &Workspace, system: &str, path: &Path) -> bool {
    let backlog = |s: &SystemDecl| path.starts_with(&s.locations.backlog);
    !ws.config.systems.iter().any(backlog) && ws.system_of(path).is_some_and(|s| s.name == system)
}

/// Tickets in ID number order, `TASK-2` before `TASK-10`.
pub fn by_id(ws: &Workspace, tickets: impl IntoIterator<Item = usize>) -> Vec<usize> {
    let mut v: Vec<usize> = tickets.into_iter().collect();
    v.sort_by_key(|t| {
        let id = &ws.items[*t].id;
        let n: u64 = id
            .rsplit('-')
            .next()
            .and_then(|n| n.parse().ok())
            .unwrap_or(u64::MAX);
        (n, id.clone())
    });
    v
}

/// A ticket's class label, or `other`.
pub fn class(ws: &Workspace, ticket: usize) -> &'static str {
    let labels = ws.items[ticket]
        .ticket
        .as_ref()
        .map(|t| t.labels.as_slice())
        .unwrap_or_default();
    CLASSES
        .iter()
        .find(|c| labels.iter().any(|l| l.eq_ignore_ascii_case(c)))
        .copied()
        .unwrap_or("other")
}

/// The version in `tag` under `pattern`, if the tag follows it.
fn version_of<'a>(pattern: &str, tag: &'a str) -> Option<&'a str> {
    let (before, after) = pattern.split_once("{version}")?;
    let v = tag.strip_prefix(before)?.strip_suffix(after)?;
    (!v.is_empty()).then_some(v)
}

/// Orders versions part by part (split on `.` and `-`), numbers numerically.
fn compare(a: &str, b: &str) -> Ordering {
    let parts = |s: &str| s.split(['.', '-']).map(String::from).collect::<Vec<_>>();
    for (x, y) in parts(a).iter().zip(parts(b).iter()) {
        let o = match (x.parse::<u64>(), y.parse::<u64>()) {
            (Ok(m), Ok(n)) => m.cmp(&n),
            _ => x.cmp(y),
        };
        if o != Ordering::Equal {
            return o;
        }
    }
    parts(a).len().cmp(&parts(b).len())
}

/// A composite release: the `system = version` pairs of
/// `releases/<name>.toml` in the system's folder, displayed as written and
/// never checked against each other (REL-006).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Composite {
    pub path: PathBuf,
    pub entries: Vec<(String, String)>,
}

pub fn composite(ws: &Workspace, system: &str, name: &str) -> Result<Composite, String> {
    let sys = ws
        .system(system)
        .ok_or_else(|| format!("unknown system `{system}`"))?;
    let path = if sys.path == Path::new(".") {
        PathBuf::from("releases")
    } else {
        sys.path.join("releases")
    }
    .join(format!("{name}.toml"));
    let text = std::fs::read_to_string(ws.root.join(&path))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let entries = text
        .lines()
        .map(|l| l.split('#').next().unwrap_or("").trim())
        .filter(|l| !l.is_empty() && !l.starts_with('['))
        .filter_map(|l| {
            let (k, v) = l.split_once('=')?;
            Some((
                k.trim().trim_matches('"').to_string(),
                v.trim().trim_matches(['"', '\'']).to_string(),
            ))
        })
        .collect();
    Ok(Composite { path, entries })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_and_tags() {
        assert_eq!(
            version_of("worker/v{version}", "worker/v1.2.0"),
            Some("1.2.0")
        );
        assert_eq!(version_of("v{version}", "worker/v1.2.0"), None);
        assert_eq!(compare("1.10.0", "1.9.3"), Ordering::Greater);
        assert_eq!(compare("1.0", "1.0.1"), Ordering::Less);
        assert_eq!(compare("2.0.0-rc.2", "2.0.0-rc.10"), Ordering::Less);
    }
}
