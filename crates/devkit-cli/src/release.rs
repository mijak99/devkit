//! `release notes`, `release diff` and `release show` (REL-004..006,
//! REL-008).

use crate::common::{print_json, slash};
use crate::{Out, SCHEMA};
use clap::{Args, Subcommand};
use devkit_core::Workspace;
use devkit_core::releases::{self, Release};
use serde_json::{Value as Json, json};
use std::collections::BTreeSet;

#[derive(Subcommand)]
pub enum ReleaseCmd {
    /// Shipped tickets by class label and partly included ones, with their requirements.
    Notes(ReleaseArgs),
    /// Planned tickets not shipped, and shipped tickets not planned.
    Diff(ReleaseArgs),
    /// A composite release file from the system's releases/ folder.
    Show {
        system: String,
        /// The file name without `.toml`.
        name: String,
        #[command(flatten)]
        out: Out,
    },
}

#[derive(Args)]
pub struct ReleaseArgs {
    system: String,
    version: String,
    /// The milestone holding the planned tickets, by ID or title, when it
    /// is not named after the version or tag.
    #[arg(long)]
    milestone: Option<String>,
    #[command(flatten)]
    out: Out,
}

pub fn run(ws: &Workspace, cmd: &ReleaseCmd) -> Result<(), String> {
    match cmd {
        ReleaseCmd::Notes(a) => notes(ws, &load(ws, a)?, a.out.json),
        ReleaseCmd::Diff(a) => diff(ws, &load(ws, a)?, a.out.json),
        ReleaseCmd::Show { system, name, out } => show(ws, system, name, out.json),
    }
}

fn load(ws: &Workspace, a: &ReleaseArgs) -> Result<Release, String> {
    releases::release(ws, &a.system, &a.version, a.milestone.as_deref())
}

fn item(ws: &Workspace, i: usize) -> Json {
    let it = &ws.items[i];
    json!({"system": it.system, "kind": it.kind.name(), "id": it.id, "title": it.title, "path": slash(&it.path)})
}

fn header(r: &Release) -> String {
    let end = if r.tagged {
        r.tag.clone()
    } else {
        format!("HEAD (no tag {} yet)", r.tag)
    };
    let start = r.previous.as_deref().unwrap_or("the first commit");
    format!(
        "# {} {}\n\nFrom {start} to {end}, {} commits.\n",
        r.system,
        r.version,
        r.commits.len()
    )
}

fn release_json(r: &Release) -> Json {
    json!({"system": r.system, "version": r.version, "tag": r.tag, "tagged": r.tagged, "previous": r.previous})
}

/// REL-004, REL-008
fn notes(ws: &Workspace, r: &Release, as_json: bool) -> Result<(), String> {
    let groups = r.groups(ws);
    let loose: Vec<_> = r.commits.iter().filter(|c| c.tickets.is_empty()).collect();
    let partial = releases::by_id(ws, r.partial.keys().copied());
    if as_json {
        let entry = |t: usize, reqs: &BTreeSet<usize>| json!({"ticket": item(ws, t), "requirements": reqs.iter().map(|q| item(ws, *q)).collect::<Vec<_>>()});
        let groups: Vec<Json> = groups
            .iter()
            .map(|(c, ts)| {
                let tickets: Vec<Json> = ts.iter().map(|t| entry(*t, &r.shipped[t])).collect();
                json!({"label": c, "tickets": tickets})
            })
            .collect();
        let commits: Vec<Json> = r
            .commits
            .iter()
            .map(|c| json!({"hash": c.hash, "subject": c.subject, "tickets": c.tickets.iter().map(|t| ws.items[*t].id.clone()).collect::<Vec<_>>()}))
            .collect();
        let mut j = release_json(r);
        j["groups"] = json!(groups);
        j["partly_included"] = json!(
            partial
                .iter()
                .map(|t| entry(*t, &r.partial[t]))
                .collect::<Vec<_>>()
        );
        j["commits"] = json!(commits);
        return print_json(&json!({"schema": SCHEMA, "kind": "release-notes", "release": j}));
    }
    let line = |t: usize, reqs: &BTreeSet<usize>| {
        let reqs: Vec<&str> = reqs.iter().map(|q| ws.items[*q].id.as_str()).collect();
        let reqs = if reqs.is_empty() {
            String::new()
        } else {
            format!(" ({})", reqs.join(", "))
        };
        format!("- {} {}{reqs}\n", ws.items[t].id, ws.items[t].title)
    };
    let mut s = header(r);
    for (c, ts) in &groups {
        s += &format!("\n## {c}\n\n");
        for t in ts {
            s += &line(*t, &r.shipped[t]);
        }
    }
    if !partial.is_empty() {
        s += "\n## Partly included\n\n";
        for t in &partial {
            s += &line(*t, &r.partial[t]);
        }
    }
    if !loose.is_empty() {
        s += "\n## Commits without a ticket\n\n";
        for c in loose {
            s += &format!("- {} {}\n", c.hash, c.subject);
        }
    }
    print!("{s}");
    Ok(())
}

/// REL-005
fn diff(ws: &Workspace, r: &Release, as_json: bool) -> Result<(), String> {
    let shipped = releases::by_id(ws, r.shipped.keys().copied());
    let (missing, extra) = r.diff(ws);
    if as_json {
        let list = |v: &[usize]| v.iter().map(|t| item(ws, *t)).collect::<Vec<_>>();
        let planned = releases::by_id(ws, r.planned.iter().copied());
        let mut j = release_json(r);
        j["planned"] = json!(list(&planned));
        j["shipped"] = json!(list(&shipped));
        j["planned_not_shipped"] = json!(list(&missing));
        j["shipped_not_planned"] = json!(list(&extra));
        return print_json(&json!({"schema": SCHEMA, "kind": "release-diff", "release": j}));
    }
    let mut s = header(r);
    s += &format!("{} planned, {} shipped.\n", r.planned.len(), shipped.len());
    for (title, list) in [
        ("Planned, not shipped", &missing),
        ("Shipped, not planned", &extra),
    ] {
        s += &format!("\n## {title}\n\n");
        if list.is_empty() {
            s += "(none)\n";
        }
        for t in list.iter() {
            s += &format!("- {} {}\n", ws.items[*t].id, ws.items[*t].title);
        }
    }
    print!("{s}");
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
