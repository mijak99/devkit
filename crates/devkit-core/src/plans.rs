//! Planned releases (ADR 0026, REL-015..REL-019): a file
//! `backlog/releases/<version>.md` per planned version of a system, with the
//! tickets that name it in their `release` key, reviewed against what the
//! commits since the latest release say.

use crate::config::SystemDecl;
use crate::item::{Item, Kind, Location};
use crate::releases::{self, Release};
use crate::tickets::{self, Saved, TicketEdit};
use crate::workspace::Change;
use crate::{Section, TicketDoc, Value, Workspace};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// A planned release as its file holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub system: String,
    pub version: String,
    /// The goal, if the file gives one.
    pub title: Option<String>,
    /// The draft release notes: the file's text.
    pub notes: String,
    /// Relative to the repository root.
    pub path: PathBuf,
    /// The tag of the version.
    pub tag: String,
    /// Whether the tag exists: the release is made and the plan is a record.
    pub tagged: bool,
}

/// What changes in a plan: absent fields stay, an empty title removes it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlanEdit {
    pub title: Option<String>,
    pub notes: Option<String>,
    /// A new version, until the tag of the plan's version exists.
    pub rename: Option<String>,
}

/// File changes for a plan, and the commit they get when the system's
/// `auto_commit` is on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanChange {
    pub changes: Vec<Change>,
    pub what: String,
    /// The tickets whose files change.
    pub tickets: Vec<String>,
    pub created: bool,
}

/// A planned release against what has happened (REL-017).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Review {
    pub plan: Plan,
    /// Planned tickets that are done, in ID order.
    pub ready: Vec<usize>,
    /// Planned tickets that are not done.
    pub unfinished: Vec<usize>,
    /// Tickets the unreleased commits name that the plan does not hold.
    pub not_planned: Vec<usize>,
    /// Ready tickets that no commit since the latest release names: the work
    /// may have shipped earlier.
    pub no_commits: Vec<usize>,
    pub warnings: Vec<String>,
}

fn system<'a>(ws: &'a Workspace, name: &str) -> Result<&'a SystemDecl, String> {
    ws.system(name)
        .ok_or_else(|| format!("unknown system `{name}`"))
}

fn dir(sys: &SystemDecl) -> PathBuf {
    sys.locations.backlog.join("releases")
}

fn read(ws: &Workspace, path: &std::path::Path) -> Result<String, String> {
    std::fs::read_to_string(ws.root.join(path)).map_err(|e| format!("{}: {e}", path.display()))
}

/// The system's planned releases and the ones made from a plan, newest
/// version first.
pub fn plans(ws: &Workspace, system_name: &str) -> Result<Vec<Plan>, String> {
    let sys = system(ws, system_name)?;
    let pattern = releases::pattern(ws, system_name)?;
    let tagged = releases::tagged_versions(ws, pattern)?;
    let folder = dir(sys);
    // An unreadable folder reads as no plans.
    let mut files: Vec<PathBuf> = std::fs::read_dir(ws.root.join(&folder))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| folder.join(e.file_name()))
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .collect();
    files.sort();
    let mut out = Vec::new();
    for path in files {
        // a file that cannot be read is not a plan
        let Ok(src) = read(ws, &path) else { continue };
        let doc = TicketDoc::parse(&src);
        let field = |k: &str| {
            doc.frontmatter()
                .and_then(|f| f.get_str(k).ok().flatten())
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
        };
        // A file is a plan when its frontmatter names a version of the form REL-012 gives.
        let Some(version) = field("version").filter(|v| releases::check_version(v).is_ok()) else {
            continue;
        };
        out.push(Plan {
            system: system_name.to_string(),
            tag: pattern.replace("{version}", &version),
            tagged: tagged.contains(&version),
            version,
            title: field("title"),
            notes: doc.body().as_str().trim().to_string(),
            path,
        });
    }
    out.sort_by(|a, b| releases::compare(&b.version, &a.version));
    Ok(out)
}

/// The plan of `version`, if there is one.
pub fn plan(ws: &Workspace, system_name: &str, version: &str) -> Result<Option<Plan>, String> {
    Ok(plans(ws, system_name)?
        .into_iter()
        .find(|p| p.version == version))
}

/// REL-021: the version to offer for a new plan: the suggested one, or the
/// next minor version after the latest release when nothing is unreleased; the
/// next minor version after the highest planned one when that is not lower.
pub fn next_version(ws: &Workspace, system_name: &str) -> Result<String, String> {
    let minor = |v: &str| {
        let mut p = v.split('.').map(|n| n.parse::<u64>().unwrap_or(0));
        let (major, minor) = (p.next().unwrap_or(0), p.next().unwrap_or(0));
        format!("{major}.{}.0", minor.saturating_add(1))
    };
    let unreleased = releases::release(ws, system_name, None)?;
    let next = releases::suggest(ws, &unreleased).map_or_else(
        || {
            let made = releases::versions(ws, system_name)?;
            Ok::<_, String>(made.first().map_or_else(|| "0.1.0".into(), |v| minor(v)))
        },
        Ok,
    )?;
    let planned = plans(ws, system_name)?.into_iter().find(|p| !p.tagged);
    Ok(match planned {
        Some(p) if releases::compare(&p.version, &next).is_ge() => minor(&p.version),
        _ => next,
    })
}

/// How many of the tickets planned in `version` are done, and how many there are.
pub fn progress(ws: &Workspace, system_name: &str, version: &str) -> (usize, usize) {
    let done = ws.done_status(system_name).ok().flatten();
    let all = tickets(ws, system_name, version);
    let finished = all
        .iter()
        .filter(|t| is_done(ws, **t, done.as_deref()))
        .count();
    (finished, all.len())
}

/// The active and completed tickets of `system_name` planned in `version`, in ID order.
pub fn tickets(ws: &Workspace, system_name: &str, version: &str) -> Vec<usize> {
    let planned = |i: &Item| {
        i.kind == Kind::Ticket
            && i.location != Location::Archived
            && i.ticket
                .as_ref()
                .and_then(|t| t.release.as_deref())
                .is_some_and(|r| r.trim() == version)
    };
    let found = ws
        .items
        .iter()
        .enumerate()
        .filter(|(_, i)| i.system == system_name && planned(i));
    releases::by_id(ws, found.map(|(n, _)| n))
}

/// The planned release a ticket names.
fn release_of(i: &Item) -> Option<&str> {
    i.ticket
        .as_ref()
        .and_then(|t| t.release.as_deref())
        .map(str::trim)
}

fn is_done(ws: &Workspace, ticket: usize, done: Option<&str>) -> bool {
    let status = ws.items[ticket]
        .ticket
        .as_ref()
        .and_then(|t| t.status.as_deref());
    status
        .zip(done)
        .is_some_and(|(s, d)| s.trim().eq_ignore_ascii_case(d.trim()))
}

/// REL-015: creates the plan of `version`, or changes the plan that exists.
/// A new version must be a version (REL-012's form), have no tag and no plan.
pub fn edit(
    ws: &Workspace,
    system_name: &str,
    version: &str,
    e: &PlanEdit,
) -> Result<PlanChange, String> {
    let sys = system(ws, system_name)?;
    let existing = plan(ws, system_name, version)?;
    let (title, notes) = (e.title.as_deref().map(str::trim), e.notes.as_deref());
    let Some(p) = existing else {
        if e.rename.is_some() {
            return Err(format!(
                "system `{system_name}` has no planned release `{version}`"
            ));
        }
        releases::check_version(version)?;
        let tag = releases::pattern(ws, system_name)?.replace("{version}", version);
        if releases::tagged_versions(ws, releases::pattern(ws, system_name)?)?
            .iter()
            .any(|v| v == version)
        {
            return Err(format!(
                "the tag `{tag}` exists: the release is made already"
            ));
        }
        let mut doc = TicketDoc::parse("---\n---\n");
        let fm = doc.frontmatter_mut().expect("frontmatter was just written");
        fm.set("version", &Value::Str(version.to_string()));
        if let Some(t) = title.filter(|t| !t.is_empty()) {
            fm.set("title", &Value::Str(t.to_string()));
        }
        let mut text = doc.render();
        if let Some(n) = notes.map(str::trim).filter(|n| !n.is_empty()) {
            text += &format!("\n{n}\n");
        }
        return Ok(PlanChange {
            changes: vec![Change {
                path: dir(sys).join(format!("{version}.md")),
                expected: None,
                text: Some(text),
            }],
            what: format!("plan release {version}"),
            tickets: Vec::new(),
            created: true,
        });
    };
    if p.tagged {
        return Err(format!(
            "release `{version}` is made (tag `{}`); its plan is fixed",
            p.tag
        ));
    }
    let src = read(ws, &p.path)?;
    let mut doc = TicketDoc::parse(&src);
    let fm = doc
        .frontmatter_mut()
        .ok_or_else(|| format!("{} has no frontmatter", p.path.display()))?;
    match title {
        Some("") => {
            fm.remove("title");
        }
        Some(t) => fm.set("title", &Value::Str(t.to_string())),
        None => {}
    }
    let new = e.rename.as_deref().map(str::trim).filter(|v| *v != version);
    if let Some(v) = new {
        releases::check_version(v)?;
        let pattern = releases::pattern(ws, system_name)?;
        if releases::tagged_versions(ws, pattern)?
            .iter()
            .any(|t| t == v)
        {
            return Err(format!(
                "the tag `{}` exists",
                pattern.replace("{version}", v)
            ));
        }
        if plan(ws, system_name, v)?.is_some() {
            return Err(format!("release `{v}` is planned already"));
        }
        fm.set("version", &Value::Str(v.to_string()));
    }
    let text = match notes {
        Some(n) => {
            let mut head = String::new();
            doc.frontmatter().expect("checked").render_into(&mut head);
            let n = n.trim();
            if n.is_empty() {
                head
            } else {
                format!("{head}\n{n}\n")
            }
        }
        None => doc.render(),
    };
    if new.is_none() && text == src {
        return Ok(PlanChange {
            changes: Vec::new(),
            what: String::new(),
            tickets: Vec::new(),
            created: false,
        });
    }
    let mut changes = Vec::new();
    let mut ids = Vec::new();
    let path = match new {
        Some(v) => {
            changes.push(Change {
                path: p.path.clone(),
                expected: Some(src.clone()),
                text: None,
            });
            dir(sys).join(format!("{v}.md"))
        }
        None => p.path.clone(),
    };
    changes.push(Change {
        expected: new.is_none().then_some(src),
        path,
        text: Some(text),
    });
    if let Some(v) = new {
        for t in tickets(ws, system_name, version) {
            let item = &ws.items[t];
            let old = read(ws, &item.path)?;
            let out = tickets::edit_unchecked(
                ws,
                sys,
                &old,
                &TicketEdit {
                    release: Some(v.to_string()),
                    ..TicketEdit::default()
                },
            )?;
            ids.push(item.id.clone());
            changes.push(Change {
                path: item.path.clone(),
                expected: Some(old),
                text: Some(out),
            });
        }
    }
    let what = match new {
        Some(v) => format!("rename planned release {version} to {v}"),
        None => format!("update planned release {version}"),
    };
    Ok(PlanChange {
        changes,
        what,
        tickets: ids,
        created: false,
    })
}

/// A milestone file's description, trimmed.
fn description(src: &str) -> String {
    let text = TicketDoc::parse(src).body().section(Section::Description);
    text.unwrap_or_default().trim().to_string()
}

/// REL-020: the plan of `version` made from active milestone `milestone` (its ID
/// or title): its title is the plan's goal, its description (unless it is only
/// the `Milestone: <title>` line devkit writes) the draft notes, and the
/// milestone's active and completed tickets that are in no release take the
/// version. Refused when one is planned in a release that is not made.
pub fn promote(
    ws: &Workspace,
    system_name: &str,
    milestone: &str,
    version: &str,
) -> Result<PlanChange, String> {
    let sys = system(ws, system_name)?;
    let same = |a: &str, b: &str| a.trim().eq_ignore_ascii_case(b.trim());
    let m = ws
        .items_of(system_name)
        .find(|i| {
            i.kind == Kind::Milestone
                && i.location == Location::Active
                && (same(&i.id, milestone) || same(&i.title, milestone))
        })
        .ok_or_else(|| format!("system `{system_name}` has no active milestone `{milestone}`"))?;
    let all = plans(ws, system_name)?;
    if all.iter().any(|p| p.version == version) {
        return Err(format!("release `{version}` is planned already"));
    }
    let text = description(&read(ws, &m.path)?);
    let notes = Some(text).filter(|t| !t.is_empty() && *t != format!("Milestone: {}", m.title));
    let mut out = edit(
        ws,
        system_name,
        version,
        &PlanEdit {
            title: Some(m.title.clone()),
            notes,
            rename: None,
        },
    )?;
    let mut elsewhere = Vec::new();
    for t in ws.items.iter().filter(|i| {
        i.system == system_name
            && i.kind == Kind::Ticket
            && i.location != Location::Archived
            && i.ticket
                .as_ref()
                .and_then(|t| t.milestone.as_deref())
                .is_some_and(|v| same(v, &m.id) || same(v, &m.title))
    }) {
        match release_of(t).filter(|r| !r.is_empty()) {
            Some(r) if all.iter().any(|p| p.version == r && !p.tagged) => {
                elsewhere.push(format!("{} ({r})", t.id));
            }
            Some(_) => {}
            None => {
                let old = read(ws, &t.path)?;
                let text = tickets::edit_unchecked(
                    ws,
                    sys,
                    &old,
                    &TicketEdit {
                        release: Some(version.to_string()),
                        ..TicketEdit::default()
                    },
                )?;
                out.tickets.push(t.id.clone());
                out.changes.push(Change {
                    path: t.path.clone(),
                    expected: Some(old),
                    text: Some(text),
                });
            }
        }
    }
    if !elsewhere.is_empty() {
        return Err(format!(
            "tickets of milestone `{}` are planned in another release: {}",
            m.id,
            elsewhere.join(", ")
        ));
    }
    out.what = format!("promote milestone {} to release {version}", m.id);
    Ok(out)
}

/// Writes a plan change as one operation, committed as ticket changes are
/// (ADR 0023).
pub fn save(ws: &Workspace, system_name: &str, c: &PlanChange) -> crate::Result<Saved> {
    let sys = ws.system(system_name).ok_or_else(|| crate::Error::Config {
        path: PathBuf::from(crate::config::FILE_NAME),
        message: format!("unknown system `{system_name}`"),
    })?;
    tickets::save_many(ws, sys, &c.changes, &c.what, &c.tickets)
}

/// REL-017: the plan of `version` against the unreleased changes.
pub fn review(ws: &Workspace, system_name: &str, version: &str) -> Result<Review, String> {
    let plan = plan(ws, system_name, version)?
        .ok_or_else(|| format!("system `{system_name}` has no planned release `{version}`"))?;
    let unreleased: Release = releases::release(ws, system_name, None)?;
    let named: BTreeSet<usize> = unreleased
        .shipped
        .keys()
        .chain(unreleased.partial.keys())
        .copied()
        .collect();
    let done = ws.done_status(system_name).map_err(|e| e.to_string())?;
    let (ready, unfinished): (Vec<usize>, Vec<usize>) = tickets(ws, system_name, version)
        .into_iter()
        .partition(|t| is_done(ws, *t, done.as_deref()));
    let no_commits = ready
        .iter()
        .copied()
        .filter(|t| !named.contains(t))
        .collect();
    // Named by unreleased commits and in no planned release at all.
    let not_planned = releases::by_id(
        ws,
        named.iter().copied().filter(|t| {
            ws.items[*t].system == system_name
                && release_of(&ws.items[*t]).is_none_or(str::is_empty)
        }),
    );
    let mut warnings = Vec::new();
    if !plan.tagged {
        if let Some(latest) =
            releases::tagged_versions(ws, releases::pattern(ws, system_name)?)?.first()
            && releases::compare(version, latest) != std::cmp::Ordering::Greater
        {
            warnings.push(format!(
                "`{version}` is not higher than the latest release `{latest}`"
            ));
        }
        if unreleased.commits.is_empty() {
            warnings.push("there are no unreleased changes yet".into());
        }
    }
    Ok(Review {
        plan,
        ready,
        unfinished,
        not_planned,
        no_commits,
        warnings,
    })
}

/// What making a release changed in the tickets (REL-019).
#[derive(Debug, Default)]
pub struct Settled {
    /// The planned tickets that were not done and lost their `release`.
    pub cleared: Vec<String>,
    /// The shipped tickets that were in no release and got this one.
    pub added: Vec<String>,
    /// Set when the tickets were written but not committed.
    pub warning: Option<String>,
}

/// The tickets `settle` changes: those that lose `version` and those that get
/// it, each in ID order.
pub(crate) fn settling(
    ws: &Workspace,
    system_name: &str,
    version: &str,
    shipped: impl Iterator<Item = usize>,
) -> Result<(Vec<usize>, Vec<usize>), String> {
    let done = ws.done_status(system_name).map_err(|e| e.to_string())?;
    let unfinished = tickets(ws, system_name, version)
        .into_iter()
        .filter(|t| !is_done(ws, *t, done.as_deref()))
        .collect();
    let unplanned = shipped.filter(|t| {
        let i = &ws.items[*t];
        i.system == system_name
            && i.location != Location::Archived
            && release_of(i).is_none_or(str::is_empty)
    });
    Ok((unfinished, releases::by_id(ws, unplanned)))
}

/// REL-019: after the tag of `version` exists, the planned tickets that are
/// not done lose their `release`, and the system's active and completed
/// tickets among `shipped` that are in no release get it.
pub fn settle(
    ws: &Workspace,
    system_name: &str,
    version: &str,
    shipped: impl Iterator<Item = usize>,
) -> Result<Settled, String> {
    let sys = system(ws, system_name)?;
    let (unfinished, unplanned) = settling(ws, system_name, version, shipped)?;
    let unfinished = unfinished.into_iter().map(|t| (t, ""));
    let unplanned = unplanned.into_iter().map(|t| (t, version));
    let mut out = Settled::default();
    let mut changes = Vec::new();
    for (t, release) in unfinished.chain(unplanned) {
        let item = &ws.items[t];
        let old = read(ws, &item.path)?;
        let text = tickets::edit_unchecked(
            ws,
            sys,
            &old,
            &TicketEdit {
                release: Some(release.to_string()),
                ..TicketEdit::default()
            },
        )?;
        let ids = if release.is_empty() {
            &mut out.cleared
        } else {
            &mut out.added
        };
        ids.push(item.id.clone());
        changes.push(Change {
            path: item.path.clone(),
            expected: Some(old),
            text: Some(text),
        });
    }
    let what = format!("update the tickets of release {version}");
    let ids = [&out.cleared[..], &out.added[..]].concat();
    out.warning = tickets::save_many(ws, sys, &changes, &what, &ids)
        .map_err(|e| e.to_string())?
        .warning;
    Ok(out)
}
