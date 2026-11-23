//! Repository-wide commands: check, commit-msg hook, ID allocation, migration, renumbering.

use crate::common::{find, print_json, slash};
use crate::{CheckArgs, NextArgs, RenumberArgs, SCHEMA};
use devkit_core::{Kind, SystemDecl, Workspace};
use serde_json::{Value as Json, json};
use std::path::Path;

/// CHECK-001: findings as `path:line: severity rule: message`, or JSON; in a
/// scoped run only findings in the system's files and about commits.
pub(crate) fn check(
    ws: &Workspace,
    scope: Option<&SystemDecl>,
    a: &CheckArgs,
) -> Result<(), String> {
    let opts = devkit_core::check::Options {
        since: a.since.clone(),
        ..Default::default()
    };
    let mut findings = devkit_core::check::check(ws, &opts);
    if let Some(sys) = scope {
        findings.retain(|f| {
            f.path.starts_with("commit ")
                || ws
                    .system_of(Path::new(&f.path))
                    .is_none_or(|s| s.name == sys.name)
        });
    }
    let errors = findings
        .iter()
        .filter(|f| f.severity == devkit_core::check::Severity::Error)
        .count();
    let warnings = findings.len() - errors;
    if a.out.json {
        let list: Vec<Json> = findings
            .iter()
            .map(|f| {
                json!({"rule": f.rule, "severity": f.severity.name(), "path": f.path, "line": f.line, "message": f.message})
            })
            .collect();
        print_json(
            &json!({"schema": SCHEMA, "kind": "check", "errors": errors, "warnings": warnings, "findings": list}),
        )?;
    } else {
        let mut s = String::new();
        for f in &findings {
            s += &format!(
                "{}:{}: {} {}: {}\n",
                f.path,
                f.line,
                f.severity.name(),
                f.rule,
                f.message
            );
        }
        s += &format!("{errors} errors, {warnings} warnings\n");
        print!("{s}");
    }
    if errors > 0 {
        Err(String::new())
    } else {
        Ok(())
    }
}

/// GIT-003: rejects a message whose references do not resolve, or that
/// leaves them unqualified in a commit spanning systems.
pub(crate) fn commit_msg(ws: &Workspace, file: &str) -> Result<(), String> {
    let raw = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    let message = devkit_core::commits::hook_message(&raw);
    let staged =
        devkit_core::git::git(&ws.root, &["diff", "--cached", "--name-only", "--relative"])?;
    let files: Vec<String> = staged.lines().map(String::from).collect();
    let problems: Vec<String> = devkit_core::commits::references(ws, &message, &files)
        .into_iter()
        .filter_map(|r| r.problem)
        .collect();
    if problems.is_empty() {
        return Ok(());
    }
    for p in &problems {
        eprintln!("devkit: {p}");
    }
    eprintln!("devkit: commit refused; fix the trailers (Task:, Req:, ADR:) and commit again");
    Err(String::new())
}

const HOOK_MARK: &str = "# devkit commit-msg hook";

/// GIT-003: writes `commit-msg` in the repository's hooks folder, calling
/// this binary by its path. A hook devkit did not write is left alone.
pub(crate) fn install_hook(ws: &Workspace) -> Result<(), String> {
    let dir = devkit_core::git::git(&ws.root, &["rev-parse", "--git-path", "hooks"])?;
    let dir = ws.root.join(dir.trim());
    let path = dir.join("commit-msg");
    if let Ok(existing) = std::fs::read_to_string(&path)
        && !existing.contains(HOOK_MARK)
    {
        return Err(format!(
            "{} exists and was not written by devkit; add this line to it: devkit hook commit-msg \"$1\"",
            path.display()
        ));
    }
    let exe = std::env::current_exe().map_err(|e| format!("cannot find the devkit binary: {e}"))?;
    let exe = exe.to_string_lossy().replace('\\', "/");
    let script = format!(
        "#!/bin/sh\n{HOOK_MARK} (GIT-003); `devkit hook install` rewrites it.\nexec \"{exe}\" hook commit-msg \"$1\"\n"
    );
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    std::fs::write(&path, script).map_err(|e| format!("{}: {e}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    println!("Installed {}", path.display());
    Ok(())
}

/// IDS-001
pub(crate) fn next(ws: &Workspace, sys: &SystemDecl, a: &NextArgs) -> Result<(), String> {
    let kind = match a.kind.to_lowercase().as_str() {
        "task" | "ticket" => Kind::Ticket,
        "adr" => Kind::Adr,
        "req" | "requirement" => Kind::Requirement,
        other => {
            return Err(format!(
                "unknown kind `{other}`; use task, adr or req <CODE>"
            ));
        }
    };
    let id = devkit_core::renumber::next_id(ws, &sys.name, kind, a.code.as_deref())?;
    println!("{id}");
    Ok(())
}

/// MIGR-004: applies every migration of this binary, or prints the diff.
pub(crate) fn migrate(ws: &Workspace, dry_run: bool) -> Result<(), String> {
    use devkit_core::migrate;
    let plan = migrate::plan(ws, migrate::MIGRATIONS)?;
    if plan.changes.is_empty() {
        println!("Nothing to migrate; schema {} is current", ws.config.schema);
    } else if dry_run {
        print!("{}", plan.diff());
    } else {
        let committed = migrate::apply(ws, &plan)?;
        println!(
            "Migrated {} file(s): {}{}",
            plan.changes.len(),
            plan.applied.join(", "),
            if committed { "; committed" } else { "" }
        );
    }
    Ok(())
}

/// IDS-003, IDS-004
pub(crate) fn renumber(
    ws: &Workspace,
    scope: Option<&SystemDecl>,
    a: &RenumberArgs,
) -> Result<(), String> {
    let item = find(ws, scope, &a.reference, None)?;
    let n = ws
        .items
        .iter()
        .position(|i| std::ptr::eq(i, item))
        .expect("find returns an item of the workspace");
    let rewrite: Vec<std::path::PathBuf> = a
        .rewrite
        .iter()
        .map(|p| p.replace('\\', "/").into())
        .collect();
    let plan = devkit_core::renumber::plan(ws, n, &rewrite)?;
    ws.write_all(&plan.changes)
        .map_err(|e| format!("renumbering {}: {e}; nothing written", plan.old))?;
    let mut s = format!("Renumbered {} to {}\n", plan.old, plan.new);
    if let Some((from, to)) = &plan.moved {
        s += &format!("  moved {} to {}\n", slash(from), slash(to));
    }
    for p in &plan.updated {
        s += &format!("  updated {}\n", slash(p));
    }
    if !plan.ambiguous.is_empty() {
        s += &format!(
            "{} is shared, so these references were left unchanged; change the ones meaning this item to {}:\n",
            plan.old, plan.new
        );
        for (p, line) in &plan.ambiguous {
            s += &format!("  {}:{line}\n", slash(p));
        }
    }
    print!("{s}");
    Ok(())
}
