//! `release list`, `release notes`, `release create` and `release show`
//! (REL-004, REL-006, REL-008..REL-014).

use crate::common::{print_json, slash};
use crate::{Out, SCHEMA};
use clap::Subcommand;
use devkit_core::Workspace;
use devkit_core::releases::{self, Release};
use serde_json::{Value as Json, json};
use std::collections::BTreeSet;

#[derive(Subcommand)]
pub enum ReleaseCmd {
    /// The system's releases (git tags), newest first.
    List {
        system: String,
        #[command(flatten)]
        out: Out,
    },
    /// A release's notes, or without a version the unreleased changes.
    Notes {
        system: String,
        version: Option<String>,
        /// Print the generated notes even when the tag holds saved ones.
        #[arg(long)]
        generated: bool,
        #[command(flatten)]
        out: Out,
    },
    /// Tag HEAD as a release. Writes, commits and pushes nothing else.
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
    ws.system(system)
        .and_then(|d| d.tag.as_ref())
        .map_or_else(String::new, |p| p.replace("{version}", version))
}

/// REL-010
fn list(ws: &Workspace, system: &str, as_json: bool) -> Result<(), String> {
    let versions = releases::versions(ws, system)?;
    if as_json {
        let releases: Vec<Json> = versions
            .iter()
            .map(|v| json!({"version": v, "tag": tag_of(ws, system, v)}))
            .collect();
        return print_json(
            &json!({"schema": SCHEMA, "kind": "release-list", "system": system, "releases": releases}),
        );
    }
    if versions.is_empty() {
        println!("(no releases)");
    }
    for v in &versions {
        println!("{v}  {}", tag_of(ws, system, v));
    }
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
    let from_file = match notes_file {
        Some("-") => Some(std::io::read_to_string(std::io::stdin()).map_err(|e| e.to_string())?),
        Some(f) => Some(std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))?),
        None => None,
    };
    let c = releases::create(ws, system, version, notes.or(from_file.as_deref()))?;
    for w in &c.warnings {
        eprintln!("warning: {w}");
    }
    if as_json {
        return print_json(
            &json!({"schema": SCHEMA, "kind": "release-created", "release": {
            "system": system, "version": version, "tag": c.tag, "commit": c.commit, "warnings": c.warnings}}),
        );
    }
    println!("Created tag {} on {}.", c.tag, c.commit);
    println!("Push it with: git push <remote> {}", c.tag);
    Ok(())
}

/// REL-006: shown as written, never validated.
fn show(ws: &Workspace, system: &str, name: &str, as_json: bool) -> Result<(), String> {
    let c = releases::composite(ws, system, name)?;
    let tag = |s: &str, v: &str| {
        ws.system(s)
            .and_then(|d| d.tag.as_ref())
            .map(|p| p.replace("{version}", v))
    };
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
