//! `devkit milestone`: list, create and close milestones (CLI-013).

use crate::common::{find, no_system, print_json};
use crate::task::report;
use crate::{Out, SCHEMA};
use clap::Subcommand;
use devkit_core::{Kind, SystemDecl, Workspace, settings};
use serde_json::{Value as Json, json};

#[derive(Subcommand)]
pub enum MilestoneCmd {
    /// List the active milestones with how many of their tickets are done.
    List {
        #[command(flatten)]
        out: Out,
    },
    /// Create a milestone in the current system, with the next `m-N` ID.
    Create { title: String },
    /// Close a milestone: its file moves to backlog/archive/milestones. Refused while an
    /// unfinished ticket names it.
    Close {
        /// `m-1` or `system:m-1`.
        id: String,
    },
}

pub fn run(ws: &Workspace, scope: Option<&SystemDecl>, cmd: &MilestoneCmd) -> Result<(), String> {
    let system = || scope.ok_or_else(|| no_system(ws));
    let failed = |e: settings::SaveError| format!("{e}; nothing written");
    match cmd {
        MilestoneCmd::List { out } => list(ws, scope, out.json),
        MilestoneCmd::Create { title } => {
            let (id, saved) = settings::add_milestone(ws, system()?, title).map_err(failed)?;
            println!("Created {id}");
            report(&saved);
            Ok(())
        }
        MilestoneCmd::Close { id } => {
            if !id.contains(':') {
                system()?;
            }
            let m = find(ws, scope, id, Some(Kind::Milestone))?;
            let sys = ws
                .system(&m.system)
                .expect("items belong to declared systems");
            let saved = settings::close_milestone(ws, sys, &m.id, None).map_err(failed)?;
            println!("Closed {}", m.id);
            report(&saved);
            Ok(())
        }
    }
}

fn list(ws: &Workspace, scope: Option<&SystemDecl>, as_json: bool) -> Result<(), String> {
    let systems = ws.config.systems.iter();
    let covered = systems.filter(|s| scope.is_none_or(|x| x.name == s.name));
    let mut rows = Vec::new();
    for s in covered {
        rows.extend(settings::milestone_progress(ws, &s.name).map_err(|e| e.to_string())?);
    }
    if as_json {
        let list: Vec<Json> = rows
            .iter()
            .map(|(m, (done, total))| {
                json!({"system": m.system, "id": m.id, "title": m.title,
                       "done": done, "total": total})
            })
            .collect();
        return print_json(
            &json!({"schema": SCHEMA, "kind": "milestone-list", "milestones": list}),
        );
    }
    let qualify = scope.is_none() && ws.config.systems.len() > 1;
    for (m, (done, total)) in rows {
        let system = if qualify {
            format!("{}:", m.system)
        } else {
            String::new()
        };
        println!("{system}{} {} ({done}/{total} done)", m.id, m.title);
    }
    Ok(())
}
