//! `release list`, `release plan`, `release notes`, `release create` and
//! `release show` (REL-004, REL-006, REL-008..REL-019).

use crate::common::{print_json, slash};
use crate::{Out, SCHEMA};
use clap::Subcommand;
use devkit_core::Workspace;
use devkit_core::plans::{self, PlanEdit, Review};
use devkit_core::releases::{self, Release};
use serde_json::{Value as Json, json};
use std::collections::BTreeSet;

#[derive(Subcommand)]
pub enum ReleaseCmd {
    /// The system's planned releases, then its releases (git tags), newest first.
    List {
        system: String,
        #[command(flatten)]
        out: Out,
    },
    /// Plan a release, or change its plan: the goal, the draft notes and the version
    /// (until it is made). Tickets join it with `task edit --release`.
    Plan {
        system: String,
        version: String,
        /// The goal; `--title ""` removes it.
        #[arg(long)]
        title: Option<String>,
        /// The draft release notes.
        #[arg(long, conflicts_with = "notes_file")]
        notes: Option<String>,
        /// Read the draft notes from a file, or `-` for standard input.
        #[arg(long)]
        notes_file: Option<String>,
        /// Change the version of the plan.
        #[arg(long)]
        rename: Option<String>,
        /// Make the plan from a milestone: its title is the goal, its description the
        /// draft notes, and its tickets without a release join the plan.
        #[arg(long, conflicts_with_all = ["title", "notes", "notes_file", "rename"])]
        from_milestone: Option<String>,
        #[command(flatten)]
        out: Out,
    },
    /// A release's notes, or without a version the unreleased changes; a planned
    /// version shows its plan against what has happened.
    Notes {
        system: String,
        version: Option<String>,
        /// Print the generated notes even when the tag holds saved ones.
        #[arg(long)]
        generated: bool,
        #[command(flatten)]
        out: Out,
    },
    /// Tag HEAD as a release. The planned tickets that are not done lose their release,
    /// and the shipped tickets in no release get this one; nothing else is written, and nothing is pushed.
    Create {
        system: String,
        version: String,
        /// The release notes; the generated notes by default.
        #[arg(long, conflicts_with = "notes_file")]
        notes: Option<String>,
        /// Read the release notes from a file, or `-` for standard input.
        #[arg(long)]
        notes_file: Option<String>,
        #[command(flatten)]
        out: Out,
    },
    /// A composite release file from the system's releases/ folder.
    Show {
        system: String,
        /// The file name without `.toml`.
        name: String,
        #[command(flatten)]
        out: Out,
    },
}

pub fn run(ws: &Workspace, cmd: &ReleaseCmd) -> Result<(), String> {
    match cmd {
        ReleaseCmd::List { system, out } => list(ws, system, out.json),
        ReleaseCmd::Plan {
            system,
            version,
            title,
            notes,
            notes_file,
            rename,
            from_milestone,
            out,
        } => {
            if let Some(m) = from_milestone {
                let c = plans::promote(ws, system, m, version)?;
                return plan(ws, system, version, c, out.json);
            }
            let notes = read_notes(notes.as_deref(), notes_file.as_deref())?;
            let edit = PlanEdit {
                title: title.clone(),
                notes,
                rename: rename.clone(),
            };
            let c = plans::edit(ws, system, version, &edit)?;
            plan(
                ws,
                system,
                edit.rename.as_deref().unwrap_or(version),
                c,
                out.json,
            )
        }
        ReleaseCmd::Notes {
            system,
            version,
            generated,
            out,
        } => notes(ws, system, version.as_deref(), *generated, out.json),
        ReleaseCmd::Create {
            system,
            version,
            notes,
            notes_file,
            out,
        } => create(
            ws,
            system,
            version,
            notes.as_deref(),
            notes_file.as_deref(),
            out.json,
        ),
        ReleaseCmd::Show { system, name, out } => show(ws, system, name, out.json),
    }
}

fn tag_of(ws: &Workspace, system: &str, version: &str) -> String {
    releases::tag_for(ws, system, version).unwrap_or_default()
}

/// REL-010, REL-018: the planned releases, then the made ones.
fn list(ws: &Workspace, system: &str, as_json: bool) -> Result<(), String> {
    let composites = releases::composites(ws, system)?;
    // A system without a tag pattern has no other releases to list.
    let untagged = ws.system(system).is_some_and(|s| s.tag.is_none());
    let (versions, plans) = if untagged && !composites.is_empty() {
        (Vec::new(), Vec::new())
    } else {
        (releases::versions(ws, system)?, plans::plans(ws, system)?)
    };
    let planned: Vec<String> = plans
        .into_iter()
        .filter(|p| !p.tagged)
        .map(|p| p.version)
        .collect();
    let all: Vec<(&String, bool)> = planned
        .iter()
        .map(|v| (v, true))
        .chain(versions.iter().map(|v| (v, false)))
        .collect();
    if as_json {
        let releases: Vec<Json> = all
            .iter()
            .map(|(v, p)| json!({"version": v, "tag": tag_of(ws, system, v), "planned": p}))
            .collect();
        return print_json(
            &json!({"schema": SCHEMA, "kind": "release-list", "system": system, "releases": releases, "composites": composites}),
        );
    }
    if all.is_empty() {
        println!("(no releases)");
    }
    for (v, p) in all {
        let note = if p { "  (planned)" } else { "" };
        println!("{v}  {}{note}", tag_of(ws, system, v));
    }
    for name in composites {
        println!("{name}  (composite)");
    }
    Ok(())
}

/// The notes text given by flag or file; `-` reads standard input.
fn read_notes(notes: Option<&str>, file: Option<&str>) -> Result<Option<String>, String> {
    Ok(match file {
        Some("-") => Some(std::io::read_to_string(std::io::stdin()).map_err(|e| e.to_string())?),
        Some(f) => Some(std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))?),
        None => notes.map(String::from),
    })
}

/// REL-015, REL-020: writes a plan change, then shows the plan as `release notes` would.
fn plan(
    ws: &Workspace,
    system: &str,
    shown: &str,
    c: plans::PlanChange,
    as_json: bool,
) -> Result<(), String> {
    let saved = plans::save(ws, system, &c).map_err(|e| e.to_string())?;
    if let Some(w) = &saved.warning {
        eprintln!("warning: {w}");
    }
    let shown = shown.trim();
    let ws = Workspace::open(&ws.root).map_err(|e| e.to_string())?;
    let review = plans::review(&ws, system, shown)?;
    if !as_json {
        let did = if c.created { "Planned" } else { "Updated" };
        println!(
            "{did} release {shown} of {system} ({}).\n",
            slash(&review.plan.path)
        );
    }
    print_review(&ws, &review, as_json)
}

fn status_of(ws: &Workspace, i: usize) -> String {
    ws.items[i]
        .ticket
        .as_ref()
        .and_then(|t| t.status.clone())
        .unwrap_or_default()
}

/// REL-017: a planned release against what has happened.
fn print_review(ws: &Workspace, r: &Review, as_json: bool) -> Result<(), String> {
    if as_json {
        let tickets = |l: &[usize]| -> Vec<Json> {
            l.iter()
                .map(|i| {
                    let mut j = item(ws, *i);
                    j["status"] = json!(status_of(ws, *i));
                    j["release"] =
                        json!(ws.items[*i].ticket.as_ref().and_then(|t| t.release.clone()));
                    j
                })
                .collect()
        };
        let p = &r.plan;
        return print_json(
            &json!({"schema": SCHEMA, "kind": "release-plan", "release": {
                "system": p.system, "version": p.version, "tag": p.tag, "title": p.title,
                "notes": p.notes, "path": slash(&p.path), "tagged": p.tagged,
                "ready": tickets(&r.ready), "unfinished": tickets(&r.unfinished),
                "not_planned": tickets(&r.not_planned), "no_commits": tickets(&r.no_commits),
                "warnings": r.warnings,
            }}),
        );
    }
    let p = &r.plan;
    let mut s = format!("# {} {} (planned, tag {})\n", p.system, p.version, p.tag);
    if let Some(t) = &p.title {
        s += &format!("{t}\n");
    }
    for w in &r.warnings {
        s += &format!("Warning: {w}\n");
    }
    let block = |title: &str, l: &[usize], show_status: bool| -> String {
        if l.is_empty() {
            return String::new();
        }
        let lines: String = l
            .iter()
            .map(|i| {
                let it = &ws.items[*i];
                let more = if show_status {
                    format!(" [{}]", status_of(ws, *i))
                } else {
                    String::new()
                };
                format!("- {} {}{more}\n", it.id, it.title)
            })
            .collect();
        format!("\n## {title}\n\n{lines}")
    };
    s += &block("Ready", &r.ready, false);
    s += &block("Not finished", &r.unfinished, true);
    s += &block(
        "Not planned (named by unreleased commits)",
        &r.not_planned,
        true,
    );
    s += &block(
        "Done, with no commits since the latest release",
        &r.no_commits,
        false,
    );
    if !p.notes.is_empty() {
        s += &format!("\n## Draft notes\n\n{}\n", p.notes);
    }
    print!("{s}");
    Ok(())
}

fn item(ws: &Workspace, i: usize) -> Json {
    let it = &ws.items[i];
    json!({"system": it.system, "kind": it.kind.name(), "id": it.id, "title": it.title, "path": slash(&it.path)})
}

fn header(r: &Release, suggested: Option<&str>) -> String {
    let end = r.tag.as_deref().unwrap_or("HEAD");
    let start = r.previous.as_deref().unwrap_or("the first commit");
    let what = r.version.as_deref().unwrap_or("unreleased");
    let mut s = format!(
        "# {} {what}\n\nFrom {start} to {end}, {} commits.\n",
        r.system,
        r.commits.len()
    );
    if let Some(v) = suggested {
        s += &format!("Suggested version: {v}\n");
    }
    s
}

/// REL-004, REL-008, REL-009, REL-013, REL-014
fn notes(
    ws: &Workspace,
    system: &str,
    version: Option<&str>,
    generated: bool,
    as_json: bool,
) -> Result<(), String> {
    if let Some(v) = version
        && let Some(p) = plans::plan(ws, system, v)?
        && !p.tagged
    {
        return print_review(ws, &plans::review(ws, system, v)?, as_json);
    }
    let r = releases::release(ws, system, version)?;
    let saved = match version {
        Some(v) => releases::message(ws, system, v)?,
        None => None,
    };
    let suggested = releases::suggest(ws, &r);
    let text = r.notes(ws);
    if as_json {
        let entry = |t: usize, reqs: &BTreeSet<usize>| json!({"ticket": item(ws, t), "requirements": reqs.iter().map(|q| item(ws, *q)).collect::<Vec<_>>()});
        let groups: Vec<Json> = r
            .groups(ws)
            .iter()
            .map(|(c, ts)| {
                let tickets: Vec<Json> = ts.iter().map(|t| entry(*t, &r.shipped[t])).collect();
                json!({"label": c, "tickets": tickets})
            })
            .collect();
        let partly: Vec<Json> = r
            .partly(ws)
            .iter()
            .map(|t| entry(*t, &r.partial[t]))
            .collect();
        let commits: Vec<Json> = r
            .commits
            .iter()
            .map(|c| json!({"hash": c.hash, "subject": c.subject, "tickets": c.tickets.iter().map(|t| ws.items[*t].id.clone()).collect::<Vec<_>>()}))
            .collect();
        let j = json!({
            "system": r.system, "version": r.version, "tag": r.tag, "previous": r.previous,
            "suggested_version": suggested, "message": saved, "generated": text,
            "groups": groups, "partly_included": partly, "commits": commits,
        });
        return print_json(&json!({"schema": SCHEMA, "kind": "release-notes", "release": j}));
    }
    let mut s = header(&r, suggested.as_deref());
    match saved.filter(|_| !generated) {
        Some(m) => s += &format!("\n{m}\n"),
        None if !text.is_empty() => s += &format!("\n{text}"),
        None => {}
    }
    print!("{s}");
    Ok(())
}

/// REL-011, REL-012
fn create(
    ws: &Workspace,
    system: &str,
    version: &str,
    notes: Option<&str>,
    notes_file: Option<&str>,
    as_json: bool,
) -> Result<(), String> {
    let from_file = read_notes(None, notes_file)?;
    let c = releases::create(ws, system, version, notes.or(from_file.as_deref()))?;
    for w in &c.warnings {
        eprintln!("warning: {w}");
    }
    if as_json {
        return print_json(
            &json!({"schema": SCHEMA, "kind": "release-created", "release": {
            "system": system, "version": version, "tag": c.tag, "commit": c.commit, "warnings": c.warnings,
            "cleared": c.cleared, "added": c.added}}),
        );
    }
    println!("Created tag {} on {}.", c.tag, c.commit);
    if !c.cleared.is_empty() {
        println!(
            "Unfinished tickets lost their release: {}.",
            c.cleared.join(", ")
        );
    }
    if !c.added.is_empty() {
        println!(
            "Shipped tickets in no release got {version}: {}.",
            c.added.join(", ")
        );
    }
    println!("Push it with: git push <remote> {}", c.tag);
    Ok(())
}

/// REL-006: shown as written, never validated.
fn show(ws: &Workspace, system: &str, name: &str, as_json: bool) -> Result<(), String> {
    let c = releases::composite(ws, system, name)?;
    let tag = |s: &str, v: &str| releases::tag_for(ws, s, v);
    if as_json {
        let entries: Vec<Json> = c
            .entries
            .iter()
            .map(|(s, v)| json!({"system": s, "version": v, "tag": tag(s, v)}))
            .collect();
        return print_json(
            &json!({"schema": SCHEMA, "kind": "release", "release": {"system": system, "name": name, "path": slash(&c.path), "entries": entries}}),
        );
    }
    let mut s = format!("# {name} ({})\n\n", slash(&c.path));
    for (sys, v) in &c.entries {
        let t = tag(sys, v)
            .map(|t| format!("  tag {t}"))
            .unwrap_or_default();
        s += &format!("{sys} {v}{t}\n");
    }
    print!("{s}");
    Ok(())
}
