//! Checking the repository: findings, the matrix and renumbering (WEB-021, WEB-022).

use devkit_core::End;
use devkit_core::check::{self, Severity};
use devkit_core::item::Kind;
use devkit_core::renumber;
use devkit_core::workspace::Workspace;
use serde::Deserialize;
use serde_json::{Value as Json, json};
use std::path::{Path, PathBuf};

use crate::Ctx;
use crate::find::selected;
use crate::pages::end;
use crate::request::{open, param, parse, version};
use crate::writes::with_saved;

fn slash(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

/// WEB-021: what `devkit check` finds in the selected systems.
pub(crate) fn findings(ctx: &Ctx, query: &str) -> Result<Json, (u16, String)> {
    let ws = open(ctx)?;
    let systems = selected(&ws, query)?;
    let since = param(query, "since").map(|s| s.trim().to_string());
    let opts = check::Options {
        since: since.filter(|s| !s.is_empty()),
        ..Default::default()
    };
    let mut found = check::check(&ws, &opts);
    let names: Vec<&str> = systems.iter().map(String::as_str).collect();
    // The page shows a revision git does not know beside its field.
    let bad = |f: &check::Finding| f.path == "git";
    let since_error = found.iter().find(|f| bad(f)).map(|f| f.message.clone());
    found.retain(|f| !bad(f));
    check::keep_systems(&ws, &mut found, &names);
    let errors = found
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .count();
    let list: Vec<Json> = found
        .iter()
        .map(|f| {
            json!({
                "rule": f.rule, "severity": f.severity.name(), "path": f.path, "line": f.line,
                "message": f.message, "item": f.item(&ws).map(|n| end(&ws, &End::Item(n))),
                "renumber": f.renumbers(&ws),
            })
        })
        .collect();
    Ok(json!({
        "errors": errors, "warnings": found.len() - errors, "findings": list,
        "since": opts.since, "since_error": since_error,
    }))
}

/// WEB-021: `devkit matrix` from the items of the selected systems.
pub(crate) fn matrix(ctx: &Ctx, query: &str) -> Result<Json, (u16, String)> {
    let mut ws = open(ctx)?;
    let systems = selected(&ws, query)?;
    let kind = |key: &str| {
        let name = param(query, key).unwrap_or_default();
        Kind::from_name(&name).ok_or_else(|| (400, format!("no item kind `{name}`")))
    };
    let (from, to) = (kind("from")?, kind("to")?);
    ws.add_history().map_err(|e| (500, e))?;
    let future = param(query, "future").is_some_and(|f| f == "1");
    let item = |n: usize| end(&ws, &End::Item(n));
    let rows: Vec<Json> = devkit_index::matrix(&ws, from, to, future)
        .iter()
        // A commit touching several systems belongs to none.
        .filter(|r| {
            let system = &ws.items[r.source].system;
            system.is_empty() || systems.contains(system)
        })
        .map(|r| {
            let hits: Vec<Json> = r
                .hits
                .iter()
                .map(|h| {
                    let path: Vec<Json> = h
                        .path
                        .iter()
                        .map(|(name, n)| json!({"relation": name, "item": item(*n)}))
                        .collect();
                    json!({"item": item(h.target), "path": path})
                })
                .collect();
            json!({"source": item(r.source), "targets": hits})
        })
        .collect();
    Ok(json!({"from": from.name(), "to": to.name(), "rows": rows}))
}

/// The item to renumber, by file and ID; the line tells two in one file apart.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Renumber {
    path: String,
    id: String,
    #[serde(default)]
    line: usize,
    /// The files whose references to a shared ID change as well.
    #[serde(default)]
    rewrite: Vec<PathBuf>,
    /// The version of the plan that was shown; needed to write it.
    version: Option<String>,
}

fn offer(
    ws: &Workspace,
    r: &Renumber,
) -> Result<(usize, renumber::Renumbering, Json), (u16, String)> {
    let named = |n: &usize| {
        let i = &ws.items[*n];
        i.path == Path::new(&r.path) && i.id == r.id
    };
    let n = (0..ws.items.len())
        .filter(named)
        .min_by_key(|n| ws.items[*n].line.abs_diff(r.line))
        .ok_or_else(|| (404, format!("no {} in {}", r.id, r.path)))?;
    let (plan, shared) = renumber::offer(ws, n, &r.rewrite).map_err(|e| (422, e))?;
    let shared: Vec<Json> = shared
        .iter()
        .map(|f| json!({"path": slash(&f.path), "lines": f.lines, "rewrite": f.rewrite}))
        .collect();
    let view = json!({
        "item": end(ws, &End::Item(n)), "old": plan.old, "new": plan.new,
        "moved": plan.moved.as_ref().map(|(from, to)| [slash(from), slash(to)]),
        "updated": plan.updated.iter().map(|p| slash(p)).collect::<Vec<_>>(),
        "shared": shared, "version": version(&format!("{plan:?}")),
    });
    Ok((n, plan, view))
}

/// WEB-022: what renumbering an item would do; nothing is written.
pub(crate) fn renumber_plan(ctx: &Ctx, body: &str) -> Result<Json, (u16, String)> {
    Ok(offer(&open(ctx)?, &parse(body)?)?.2)
}

/// WEB-022: writes the plan that was shown. When it would be another one by
/// this time, nothing is written and the answer (409) holds the current plan.
pub(crate) fn renumber(ctx: &Ctx, body: &str) -> Result<(u16, Json), (u16, String)> {
    let r: Renumber = parse(body)?;
    let ws = open(ctx)?;
    let (n, plan, view) = offer(&ws, &r)?;
    let stale = |current: Json| {
        let error = "the files changed after this was shown, so nothing was written";
        Ok((409, json!({"error": error, "current": current})))
    };
    if view["version"].as_str() != r.version.as_deref() {
        return stale(view);
    }
    match renumber::apply(&ws, n, &plan) {
        Ok(saved) => Ok((200, with_saved(view, &saved))),
        Err(devkit_core::Error::Changed(_)) => stale(offer(&open(ctx)?, &r)?.2),
        Err(e) => Err((500, format!("{e}; nothing written"))),
    }
}
