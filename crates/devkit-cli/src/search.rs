//! `devkit search`: arguments and its plain text and JSON output (CLI-009).

use crate::common::print_json;
use crate::{Out, SCHEMA};
use clap::Args;
use devkit_core::search::{self, Filter, Query};
use devkit_core::{Location, SystemDecl, Workspace};
use serde_json::{Value as Json, json};

#[derive(Args)]
pub struct SearchArgs {
    /// Words that must all occur in an item's ID, title or text.
    query: Vec<String>,
    /// Only this kind: ticket, requirement, adr or design.
    #[arg(long)]
    kind: Option<String>,
    /// Only tickets with this status.
    #[arg(short, long)]
    status: Option<String>,
    /// Only tickets with this label.
    #[arg(short, long)]
    label: Option<String>,
    /// Only tickets in this milestone.
    #[arg(short, long)]
    milestone: Option<String>,
    /// Only tickets assigned to this person.
    #[arg(short, long)]
    assignee: Option<String>,
    /// Only tickets with this priority.
    #[arg(long)]
    priority: Option<String>,
    /// Show at most this many results.
    #[arg(long, default_value_t = 200)]
    limit: usize,
    #[command(flatten)]
    out: Out,
}

pub fn run(ws: &Workspace, scope: Option<&SystemDecl>, a: &SearchArgs) -> Result<(), String> {
    let systems: Vec<String> = scope.map_or_else(
        || ws.config.systems.iter().map(|s| s.name.clone()).collect(),
        |s| vec![s.name.clone()],
    );
    let qualify = systems.len() > 1;
    let filter = Filter {
        status: a.status.clone(),
        label: a.label.clone(),
        milestone: a.milestone.clone(),
        assignee: a.assignee.clone(),
        priority: a.priority.clone(),
        release: None,
    };
    let q = Query::new(&a.query.join(" "), a.kind.as_deref(), systems, filter)?;
    let hits = search::search(ws, &q);
    let shown = hits.iter().take(a.limit);
    if a.out.json {
        let results: Vec<Json> = shown
            .map(|h| {
                let i = h.item;
                json!({
                    "system": i.system, "kind": i.kind.name(), "id": i.id, "title": i.title,
                    "location": match i.location {
                        Location::Active => "active",
                        Location::Completed => "completed",
                        Location::Archived => "archived",
                    },
                    "snippet": h.snippet,
                })
            })
            .collect();
        return print_json(
            &json!({"schema": SCHEMA, "kind": "search", "total": hits.len(), "results": results}),
        );
    }
    let mut s = String::new();
    for h in shown {
        let i = h.item;
        let id = if qualify {
            format!("{}:{}", i.system, i.id)
        } else {
            i.id.clone()
        };
        s += &format!("{id} - {} ({})\n", i.title, i.kind.name());
        if !h.snippet.is_empty() {
            s += &format!("    {}\n", h.snippet);
        }
    }
    if hits.len() > a.limit {
        s += &format!("showing {} of {}\n", a.limit, hits.len());
    }
    print!("{s}");
    Ok(())
}
