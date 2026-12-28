//! Releases: git tags, with what shipped in the commits of a system's tag
//! range, the unreleased changes, creating a release, and composite release
//! files (REL-001, REL-003, REL-004, REL-006, REL-008..REL-014).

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
    /// `None` for the unreleased changes (REL-009).
    pub version: Option<String>,
    /// The tag `version` takes under the system's pattern (REL-001).
    pub tag: Option<String>,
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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shipped {
    pub hash: String,
    pub subject: String,
    pub tickets: Vec<usize>,
    /// Marked breaking: `!` after the type, or a `BREAKING CHANGE` trailer.
    pub breaking: bool,
    /// A `feat` commit.
    pub feature: bool,
}

/// The system's `tag` pattern, which must hold `{version}` (REL-001).
pub(crate) fn pattern<'a>(ws: &'a Workspace, system: &str) -> Result<&'a str, String> {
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
pub(crate) fn tagged_versions(ws: &Workspace, pattern: &str) -> Result<Vec<String>, String> {
    let tags = git::git(&ws.root, &["tag", "--list"])?;
    let mut v: Vec<String> = tags
        .lines()
        .filter_map(|t| version_of(pattern, t.trim()))
        .map(String::from)
        .collect();
    v.sort_by(|a, b| compare(b, a));
    Ok(v)
}

/// The system's released versions: its tags under its pattern, newest first
/// (REL-010).
pub fn versions(ws: &Workspace, system: &str) -> Result<Vec<String>, String> {
    tagged_versions(ws, pattern(ws, system)?)
}

/// The release `version` of `system`, or its unreleased changes (REL-009)
/// when `version` is `None`.
pub fn release(ws: &Workspace, system: &str, version: Option<&str>) -> Result<Release, String> {
    collect(ws, system, version, true)
}

/// REL-013: the version to suggest for the unreleased changes of `system`.
/// It does not work out their tickets and requirements, which runs git for
/// every spec file a commit changed.
pub fn suggested(ws: &Workspace, system: &str) -> Result<Option<String>, String> {
    Ok(suggest(ws, &collect(ws, system, None, false)?))
}

/// `release`; without `references` its tickets and requirements stay empty.
fn collect(
    ws: &Workspace,
    system: &str,
    version: Option<&str>,
    references: bool,
) -> Result<Release, String> {
    let pattern = pattern(ws, system)?;
    let mut versions = tagged_versions(ws, pattern)?;
    let (tag, end) = match version {
        Some(v) => {
            if !versions.iter().any(|x| x == v) {
                return Err(format!("system `{system}` has no release `{v}`"));
            }
            versions.retain(|x| compare(x, v) == Ordering::Less);
            let tag = pattern.replace("{version}", v);
            (Some(tag.clone()), tag)
        }
        None => (None, "HEAD".to_string()),
    };
    let previous = versions.first().map(|v| pattern.replace("{version}", v));
    let range = previous
        .as_ref()
        .map_or(end.clone(), |p| format!("{p}..{end}"));

    let mut out = Release {
        system: system.to_string(),
        version: version.map(String::from),
        tag,
        previous,
        commits: Vec::new(),
        shipped: BTreeMap::new(),
        partial: BTreeMap::new(),
    };
    for c in git::log(&ws.root, &range)? {
        if !c.files.iter().any(|f| counts(ws, system, Path::new(f))) {
            continue;
        }
        let refs = if references {
            commits::references(ws, &c.message, &c.files)
        } else {
            Vec::new()
        };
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
        let subject = c.message.lines().next().unwrap_or("");
        let kind = subject.split_once(':').map_or("", |(k, _)| k);
        out.commits.push(Shipped {
            hash: c.hash[..c.hash.len().min(7)].to_string(),
            subject: subject.to_string(),
            tickets,
            breaking: kind.ends_with('!')
                || c.message
                    .lines()
                    .skip(1)
                    .any(|l| l.starts_with("BREAKING CHANGE") || l.starts_with("BREAKING-CHANGE")),
            feature: {
                let k = kind.trim_end_matches('!');
                k == "feat" || k.starts_with("feat(")
            },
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
    Ok(out)
}

/// REL-014: the message of the annotated tag of release `version`, if it
/// has one. A lightweight tag has none.
pub fn message(ws: &Workspace, system: &str, version: &str) -> Result<Option<String>, String> {
    let tag = pattern(ws, system)?.replace("{version}", version);
    let out = git::git(
        &ws.root,
        &[
            "for-each-ref",
            "--format=%(objecttype)%0a%(contents)",
            &format!("refs/tags/{tag}"),
        ],
    )?;
    Ok(out
        .split_once('\n')
        .filter(|(kind, text)| *kind == "tag" && !text.trim().is_empty())
        .map(|(_, text)| text.trim_end().to_string()))
}

/// REL-013: the version to suggest for the unreleased changes `r`.
pub fn suggest(ws: &Workspace, r: &Release) -> Option<String> {
    if r.version.is_some() || r.commits.is_empty() {
        return None;
    }
    let Some(previous) = &r.previous else {
        return Some("0.1.0".into());
    };
    let latest = version_of(pattern(ws, &r.system).ok()?, previous)?;
    let [major, minor, patch] = latest
        .split('.')
        .map(|p| p.parse::<u64>().ok())
        .collect::<Option<Vec<_>>>()?[..]
    else {
        return None;
    };
    let any = |f: fn(&Shipped) -> bool| r.commits.iter().any(f);
    let next = if any(|c| c.breaking) {
        if major == 0 {
            (0, minor + 1, 0)
        } else {
            (major + 1, 0, 0)
        }
    } else if any(|c| c.feature) {
        (major, minor + 1, 0)
    } else {
        (major, minor, patch + 1)
    };
    Some(format!("{}.{}.{}", next.0, next.1, next.2))
}

/// What `create` made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Created {
    pub tag: String,
    pub commit: String,
    pub warnings: Vec<String>,
    /// The planned tickets that were not done and lost their `release` (REL-019).
    pub cleared: Vec<String>,
    /// The shipped tickets that were in no release and got this one (REL-019).
    pub added: Vec<String>,
}

/// REL-012: a version is three dot-separated numbers without leading zeros.
pub(crate) fn check_version(version: &str) -> Result<(), String> {
    let numbers = version.split('.').collect::<Vec<_>>();
    if numbers.len() != 3
        || numbers.iter().any(|n| {
            n.is_empty()
                || !n.bytes().all(|b| b.is_ascii_digit())
                || (n.len() > 1 && n.starts_with('0'))
        })
    {
        return Err(format!(
            "`{version}` is not a version: use three dot-separated numbers without leading zeros, such as 1.4.0"
        ));
    }
    Ok(())
}

/// What `create` would do for a version, for a person to confirm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preview {
    pub tag: String,
    /// The commit that gets it.
    pub commit: String,
    /// The notes it is made with when none are given: the plan's draft ones,
    /// else the generated ones.
    pub notes: String,
    pub warnings: Vec<String>,
    /// The tickets that would lose their `release`, and those that would get
    /// this one (REL-019).
    pub cleared: Vec<String>,
    pub added: Vec<String>,
}

/// REL-012: refuses what `create` refuses, whatever the notes, and says what
/// it would do. Nothing is written.
pub fn preview(ws: &Workspace, system: &str, version: &str) -> Result<Preview, String> {
    let (p, _) = prepare(ws, system, version)?;
    Ok(p)
}

fn prepare(ws: &Workspace, system: &str, version: &str) -> Result<(Preview, Release), String> {
    let pattern = pattern(ws, system)?;
    check_version(version)?;
    let tag = pattern.replace("{version}", version);
    if !git::git(&ws.root, &["tag", "--list", &tag])?
        .trim()
        .is_empty()
    {
        return Err(format!("the tag `{tag}` exists"));
    }
    if let Some(latest) = tagged_versions(ws, pattern)?.first()
        && compare(version, latest) != Ordering::Greater
    {
        return Err(format!(
            "`{version}` is not higher than the latest release `{latest}`"
        ));
    }
    let r = release(ws, system, None)?;
    if r.commits.is_empty() {
        return Err(format!("system `{system}` has no unreleased changes"));
    }
    let drafted = crate::plans::plan(ws, system, version)?
        .map(|p| p.notes)
        .filter(|n| !n.trim().is_empty());
    let mut warnings = Vec::new();
    // devkit's own index is not part of the work (it is ignored once `init` ran)
    let status = git::git(&ws.root, &["status", "--porcelain"])?;
    if status
        .lines()
        .any(|l| !l.get(3..).unwrap_or("").starts_with(".devkit/"))
    {
        warnings.push("files have uncommitted changes, which the release does not include".into());
    }
    let commit = git::git(&ws.root, &["rev-parse", "--short", "HEAD"])?
        .trim()
        .to_string();
    let (cleared, added) = crate::plans::settling(ws, system, version, r.shipped.keys().copied())?;
    let ids = |l: Vec<usize>| l.iter().map(|t| ws.items[*t].id.clone()).collect();
    let preview = Preview {
        tag,
        commit,
        notes: drafted.unwrap_or_else(|| r.notes(ws)),
        warnings,
        cleared: ids(cleared),
        added: ids(added),
    };
    Ok((preview, r))
}

/// REL-011, REL-012, REL-019: tags `HEAD` as release `version` of `system`,
/// with `notes`, else the plan's draft notes, else the unreleased changes'
/// generated notes as the message. Then the planned tickets that are not done
/// lose their `release` and the shipped ones that are in no release get
/// `version`; nothing else is written, and nothing is pushed. A
/// version is three numbers (REL-012); hand-made pre-release tags are ordered
/// but not made here.
pub fn create(
    ws: &Workspace,
    system: &str,
    version: &str,
    notes: Option<&str>,
) -> Result<Created, String> {
    let (p, r) = prepare(ws, system, version)?;
    let text = notes.map_or(p.notes, |n| n.trim().to_string());
    if text.trim().is_empty() {
        return Err("the release notes are empty".into());
    }
    let mut warnings = p.warnings;
    git::git_with_input(
        &ws.root,
        &[
            "tag",
            "-a",
            &p.tag,
            "--cleanup=whitespace",
            "-F",
            "-",
            &p.commit,
        ],
        &text,
    )?;
    // The tag is made, so a failure here is a warning, not a refusal.
    let shipped = r.shipped.keys().copied();
    let settled = crate::plans::settle(ws, system, version, shipped).unwrap_or_else(|e| {
        warnings.push(format!(
            "the tag is made, but updating the release of its tickets failed: {e}"
        ));
        Default::default()
    });
    warnings.extend(settled.warning);
    Ok(Created {
        tag: p.tag,
        commit: p.commit,
        warnings,
        cleared: settled.cleared,
        added: settled.added,
    })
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

    /// REL-008: the partly included tickets, in ID order.
    pub fn partly(&self, ws: &Workspace) -> Vec<usize> {
        by_id(ws, self.partial.keys().copied())
    }

    /// The generated notes as Markdown (REL-004, REL-008): the shipped
    /// groups, the partly included tickets, then the commits naming no
    /// ticket; empty when there is nothing.
    pub fn notes(&self, ws: &Workspace) -> String {
        let line = |t: usize, reqs: &BTreeSet<usize>| {
            let reqs: Vec<&str> = reqs.iter().map(|q| ws.items[*q].id.as_str()).collect();
            let reqs = if reqs.is_empty() {
                String::new()
            } else {
                format!(" ({})", reqs.join(", "))
            };
            format!("- {} {}{reqs}\n", ws.items[t].id, ws.items[t].title)
        };
        let mut sections: Vec<String> = Vec::new();
        for (c, ts) in self.groups(ws) {
            let lines: String = ts.iter().map(|t| line(*t, &self.shipped[t])).collect();
            sections.push(format!("## {c}\n\n{lines}"));
        }
        let partly = self.partly(ws);
        if !partly.is_empty() {
            let lines: String = partly.iter().map(|t| line(*t, &self.partial[t])).collect();
            sections.push(format!("## Partly included\n\n{lines}"));
        }
        let loose: String = self
            .commits
            .iter()
            .filter(|c| c.tickets.is_empty())
            .map(|c| format!("- {} {}\n", c.hash, c.subject))
            .collect();
        if !loose.is_empty() {
            sections.push(format!("## Commits without a ticket\n\n{loose}"));
        }
        sections.join("\n")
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

/// Orders versions by semver precedence: the numbers before a `-` part by
/// part (a part that is not a number ranks below any number, so a stray tag
/// never counts as the latest release), then a version with a pre-release
/// suffix below the same version without one, suffixes dot-separated part by
/// part with numbers below words.
pub fn compare(a: &str, b: &str) -> Ordering {
    fn split(s: &str) -> (&str, Option<&str>) {
        s.split_once('-').map_or((s, None), |(c, p)| (c, Some(p)))
    }
    fn parts(a: &str, b: &str, rank: fn(&str, &str) -> Ordering) -> Ordering {
        let (x, y): (Vec<&str>, Vec<&str>) = (a.split('.').collect(), b.split('.').collect());
        x.iter()
            .zip(&y)
            .map(|(p, q)| rank(p, q))
            .find(|o| o.is_ne())
            .unwrap_or_else(|| x.len().cmp(&y.len()))
    }
    fn core(x: &str, y: &str) -> Ordering {
        match (x.parse::<u64>(), y.parse::<u64>()) {
            (Ok(m), Ok(n)) => m.cmp(&n),
            (Ok(_), Err(_)) => Ordering::Greater,
            (Err(_), Ok(_)) => Ordering::Less,
            _ => x.cmp(y),
        }
    }
    fn word(x: &str, y: &str) -> Ordering {
        match (x.parse::<u64>(), y.parse::<u64>()) {
            (Ok(m), Ok(n)) => m.cmp(&n),
            (Ok(_), Err(_)) => Ordering::Less,
            (Err(_), Ok(_)) => Ordering::Greater,
            _ => x.cmp(y),
        }
    }
    let ((ca, pa), (cb, pb)) = (split(a), split(b));
    parts(ca, cb, core).then_with(|| match (pa, pb) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(x), Some(y)) => parts(x, y, word),
    })
}

/// A composite release: the `system = version` pairs of
/// `releases/<name>.toml` in the system's folder, displayed as written and
/// never checked against each other (REL-006).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Composite {
    pub path: PathBuf,
    pub entries: Vec<(String, String)>,
}

/// The tag `version` takes under `system`'s pattern; None for a system devkit
/// does not know or one without a pattern.
pub fn tag_for(ws: &Workspace, system: &str, version: &str) -> Option<String> {
    let pattern = ws.system(system)?.tag.as_ref()?;
    Some(pattern.replace("{version}", version))
}

/// The folder of `system`'s composite releases, relative to the root.
fn composite_dir(ws: &Workspace, system: &str) -> Result<PathBuf, String> {
    let sys = ws
        .system(system)
        .ok_or_else(|| format!("unknown system `{system}`"))?;
    Ok(if sys.path == Path::new(".") {
        PathBuf::from("releases")
    } else {
        sys.path.join("releases")
    })
}

/// The names of `system`'s composite releases, in name order.
pub fn composites(ws: &Workspace, system: &str) -> Result<Vec<String>, String> {
    let dir = composite_dir(ws, system)?;
    if !ws.root.join(&dir).is_dir() {
        return Ok(Vec::new());
    }
    let entries =
        std::fs::read_dir(ws.root.join(&dir)).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|e| Some(e.file_name().to_str()?.strip_suffix(".toml")?.to_string()))
        .collect();
    names.sort();
    Ok(names)
}

pub fn composite(ws: &Workspace, system: &str, name: &str) -> Result<Composite, String> {
    let path = composite_dir(ws, system)?.join(format!("{name}.toml"));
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
        assert_eq!(compare("2.0.0", "2.0.0-rc.1"), Ordering::Greater);
        assert_eq!(compare("1.0.0-rc.1", "1.0.0-alpha"), Ordering::Greater);
        assert_eq!(compare("1.0.0-1", "1.0.0-rc"), Ordering::Less);
        assert_eq!(compare("foo.bar", "0.1.0"), Ordering::Less);
    }
}
