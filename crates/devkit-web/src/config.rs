//! Configuration views and saves (WEB-009).

use devkit_core::item::{Item, Kind, Location};
use devkit_core::relations::{self, RelationType};
use devkit_core::settings::{self, SaveError};
use devkit_core::tickets::{self, Saved};
use devkit_core::{BacklogConfig, Workspace};
use serde::Deserialize;
use serde_json::{Value as Json, json};
use std::path::Path;

use crate::Ctx;
use crate::request::{file_text, open, param, parse, read, system, version};
use crate::writes::with_saved;

pub(crate) fn active_milestones<'a>(ws: &'a Workspace, sys: &'a str) -> Vec<&'a Item> {
    let mut m: Vec<&Item> = ws
        .items_of(sys)
        .filter(|i| i.kind == Kind::Milestone && i.location == Location::Active)
        .collect();
    m.sort_by_key(|i| tickets::order(i));
    m
}

/// One version over the active milestones' paths and texts.
pub(crate) fn milestones_version(ws: &Workspace, sys: &str) -> Result<String, (u16, String)> {
    let mut all = String::new();
    for i in active_milestones(ws, sys) {
        all.push_str(&i.path.to_string_lossy());
        all.push('\0');
        all.push_str(&read(ws, i)?);
        all.push('\0');
    }
    Ok(version(&all))
}

/// The settings of the system `?system=` names (the first one when it names
/// none), and the repository's.
pub(crate) fn config_view(ctx: &Ctx, query: &str) -> Result<Json, (u16, String)> {
    let ws = open(ctx)?;
    let name = param(query, "system").unwrap_or_default();
    let sys = ws.system(&name).unwrap_or(&ws.config.systems[0]);
    let yml = file_text(&ws, &settings::config_yml(&ws, sys))?;
    let cfg = BacklogConfig::parse(&yml).map_err(|e| (500, e))?;
    let toml = file_text(&ws, Path::new(devkit_core::config::FILE_NAME))?;
    let milestones: Vec<Json> = active_milestones(&ws, &sys.name)
        .iter()
        .map(|i| json!({"id": i.id, "title": i.title}))
        .collect();
    let systems: Vec<Json> = ws
        .config
        .systems
        .iter()
        .map(|s| {
            json!({"name": s.name, "path": s.path.to_string_lossy().replace('\\', "/"),
                   "tag": s.tag, "tests": s.tests})
        })
        .collect();
    Ok(json!({
        "system": sys.name,
        "backlog": {"statuses": cfg.statuses, "default_status": cfg.default_status,
                    "labels": cfg.labels, "version": version(&yml)},
        "milestones": {"list": milestones, "version": milestones_version(&ws, &sys.name)?},
        "devkit": {"systems": systems, "relations": ws.config.relations,
                   "builtins": relations::default_types(), "version": version(&toml)},
    }))
}

#[derive(Deserialize)]
pub(crate) struct ConfigEdit<T> {
    version: String,
    #[serde(flatten)]
    edit: T,
}

#[derive(Deserialize)]
pub(crate) struct MilestonesEdit {
    list: Vec<settings::Milestone>,
}

#[derive(Deserialize)]
pub(crate) struct DevkitEdit {
    systems: Vec<settings::System>,
    relations: Vec<RelationType>,
}

/// WEB-011: adds a milestone (`{"title": ...}`) or closes one, without a form version: the
/// writes check the files they replace.
pub(crate) fn milestone_action(
    ctx: &Ctx,
    system_name: &str,
    close: Option<&str>,
    body: &str,
) -> Result<Json, (u16, String)> {
    #[derive(Deserialize)]
    struct New {
        title: String,
    }
    let ws = open(ctx)?;
    let sys = system(&ws, system_name)?;
    let saved = match close {
        Some(id) => settings::close_milestone(&ws, sys, id),
        None => settings::add_milestone(&ws, sys, &parse::<New>(body)?.title).map(|(_, s)| s),
    }
    .map_err(refused)?;
    Ok(with_saved(json!({"system": sys.name}), &saved))
}

/// 422 for a change that is not allowed, otherwise as `stale`.
fn refused(e: SaveError) -> (u16, String) {
    match e {
        SaveError::Refused(why) => (422, why),
        SaveError::Write(e) => stale(e),
    }
}

pub(crate) fn stale(e: devkit_core::Error) -> (u16, String) {
    match e {
        devkit_core::Error::Changed(_) | devkit_core::Error::Exists(_) => (409, STALE.to_string()),
        e => (500, e.to_string()),
    }
}

pub(crate) const STALE: &str = "the file changed on disk after it was shown; reload to see it";

/// WEB-009: a section's save, refused with 409 when its file changed since
/// it was shown and with 422 when the change is invalid.
pub(crate) fn save_config(ctx: &Ctx, section: &[&str], body: &str) -> Result<Saved, (u16, String)> {
    let ws = open(ctx)?;
    let current = |now: String, shown: &str| {
        if now == shown {
            Ok(())
        } else {
            Err((409, STALE.to_string()))
        }
    };
    match section {
        ["devkit"] => {
            let e: ConfigEdit<DevkitEdit> = parse(body)?;
            let text = file_text(&ws, Path::new(devkit_core::config::FILE_NAME))?;
            current(version(&text), &e.version)?;
            settings::save_devkit(&ws, &text, &e.edit.systems, &e.edit.relations)
        }
        [s, "backlog"] => {
            let e: ConfigEdit<settings::BacklogSettings> = parse(body)?;
            let sys = system(&ws, s)?;
            let text = file_text(&ws, &settings::config_yml(&ws, sys))?;
            current(version(&text), &e.version)?;
            settings::save_backlog(&ws, sys, &text, &e.edit)
        }
        [s, "milestones"] => {
            let e: ConfigEdit<MilestonesEdit> = parse(body)?;
            let sys = system(&ws, s)?;
            current(milestones_version(&ws, s)?, &e.version)?;
            settings::save_milestones(&ws, sys, &e.edit.list)
        }
        _ => return Err((404, "no such settings section".into())),
    }
    .map_err(refused)
}
