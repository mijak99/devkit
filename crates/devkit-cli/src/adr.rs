//! `devkit adr`: the ADRs and their status (CLI-012).

use crate::common::{print_json, slash};
use crate::{Out, SCHEMA};
use clap::Subcommand;
use devkit_core::check::adr_status;
use devkit_core::{Item, Kind, SystemDecl, Workspace};
use serde_json::{Value as Json, json};

#[derive(Subcommand)]
pub enum AdrCmd {
    /// List the ADRs with their status, in number order.
    List {
        #[command(flatten)]
        out: Out,
    },
}

pub fn run(ws: &Workspace, scope: Option<&SystemDecl>, cmd: &AdrCmd) -> Result<(), String> {
    let AdrCmd::List { out } = cmd;
    // Items come system by system, a system's ADRs in file name order.
    let adrs: Vec<&Item> = ws
        .items
        .iter()
        .filter(|i| i.kind == Kind::Adr && scope.is_none_or(|s| s.name == i.system))
        .collect();
    if out.json {
        let list: Vec<Json> = adrs
            .iter()
            .map(|i| {
                json!({"system": i.system, "id": i.id, "title": i.title,
                       "status": adr_status(ws, i), "path": slash(&i.path)})
            })
            .collect();
        return print_json(&json!({"schema": SCHEMA, "kind": "adr-list", "adrs": list}));
    }
    let qualify = scope.is_none() && ws.config.systems.len() > 1;
    for i in adrs {
        let system = if qualify {
            format!("{}:", i.system)
        } else {
            String::new()
        };
        let status = adr_status(ws, i).map_or(String::new(), |s| format!(" [{s}]"));
        println!("{system}{} {}{status}", i.id, i.title);
    }
    Ok(())
}
