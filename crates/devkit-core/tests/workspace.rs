//! Systems and item discovery over a meshar-like repository.

use devkit_core::{Kind, Location, ReqStatus, Resolution, Workspace};
use std::fs;
use std::path::{Path, PathBuf};

fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

fn ticket(id: &str, title: &str) -> String {
    format!("---\nid: {id}\ntitle: {title}\nstatus: To Do\n---\n\n## Description\n")
}

fn spec(code: &str, body: &str) -> String {
    format!("---\ncapability: X\ncode: {code}\n---\n# X\n\n## Requirements\n\n{body}")
}

fn meshar() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    write(
        r,
        "devkit.toml",
        "schema = 1\n[[system]]\nname = \"meshar\"\npath = \".\"\n[[system]]\nname = \"worker\"\npath = \"worker\"\n[[system]]\nname = \"frontend\"\npath = \"frontend\"\n",
    );
    write(
        r,
        "backlog/tasks/task-1 - Root.md",
        &ticket("TASK-1", "Root work"),
    );
    write(
        r,
        "backlog/drafts/draft-1 - Idea.md",
        &ticket("DRAFT-1", "Idea"),
    );
    write(
        r,
        "backlog/milestones/m-1 - v2.md",
        "---\nid: m-1\ntitle: \"2.0\"\n---\n",
    );
    write(
        r,
        "backlog/decisions/decision-1 - Old.md",
        &ticket("decision-1", "Old"),
    );
    write(r, "backlog/tasks/readme.md", "# Tasks\n");
    write(
        r,
        "docs/specs/sync.md",
        &spec(
            "SYNC",
            "### SYNC-001: Approved\nStatus: approved\nText.\n\n### SYNC-002: Later\nStatus: future\n\n### SYNC-003: Odd\nStatus: draft\n\n### SYNC-004: None\nThe system SHALL.\n\n```\n### SYNC-009: Not a requirement\n```\n",
        ),
    );
    write(
        r,
        "docs/adr/0001-use-rust.md",
        "# 0001. Use Rust\nStatus: Accepted\n",
    );
    write(r, "docs/design/architecture.md", "# Architecture\n");
    write(r, "docs/design/sub/flow.md", "# Flow\n");
    write(
        r,
        "worker/backlog/tasks/task-1 - Worker.md",
        &ticket("TASK-1", "Worker work"),
    );
    write(
        r,
        "worker/backlog/completed/task-2 - Done.md",
        &ticket("TASK-2", "Done"),
    );
    write(
        r,
        "worker/backlog/archive/tasks/task-3 - Gone.md",
        &ticket("TASK-3", "Gone"),
    );
    write(
        r,
        "worker/docs/specs/api.md",
        &spec("API", "### API-003: Contract\nStatus: approved\n"),
    );
    write(
        r,
        "frontend/docs/specs/api.md",
        &spec("API", "### API-003: Client side\nStatus: approved\n"),
    );
    write(
        r,
        "experiments/backlog/tasks/task-9 - Stray.md",
        &ticket("TASK-9", "Stray"),
    );
    write(
        r,
        "experiments/docs/specs/x.md",
        &spec("XX", "### XX-001: Stray\nStatus: approved\n"),
    );
    dir
}

fn ids(ws: &Workspace, system: &str, kind: Kind) -> Vec<String> {
    ws.items_of(system)
        .filter(|i| i.kind == kind)
        .map(|i| i.id.clone())
        .collect()
}

// SYS-001, SYS-002, STORE-005
#[test]
fn items_belong_to_the_deepest_declared_system() {
    let dir = meshar();
    let ws = Workspace::open(dir.path()).unwrap();
    assert!(ws.problems.is_empty(), "{:?}", ws.problems);
    assert_eq!(ids(&ws, "meshar", Kind::Ticket), ["TASK-1"]);
    assert_eq!(ids(&ws, "meshar", Kind::Draft), ["DRAFT-1"]);
    assert_eq!(ids(&ws, "meshar", Kind::Milestone), ["m-1"]);
    assert_eq!(ids(&ws, "meshar", Kind::Adr), ["0001"]);
    assert_eq!(
        ids(&ws, "meshar", Kind::Design),
        ["architecture", "sub/flow"]
    );
    assert_eq!(
        ids(&ws, "worker", Kind::Ticket),
        ["TASK-1", "TASK-2", "TASK-3"]
    );
    assert_eq!(ids(&ws, "worker", Kind::Requirement), ["API-003"]);
    assert_eq!(ids(&ws, "frontend", Kind::Requirement), ["API-003"]);
    let worker_tickets: Vec<_> = ws
        .items_of("worker")
        .filter(|i| i.kind == Kind::Ticket)
        .map(|i| i.location)
        .collect();
    assert_eq!(
        worker_tickets,
        [Location::Active, Location::Completed, Location::Archived]
    );
    assert_eq!(
        ws.system_of(Path::new("worker/docs/specs/api.md"))
            .unwrap()
            .name,
        "worker"
    );
    assert_eq!(
        ws.system_of(Path::new("docs/specs/sync.md")).unwrap().name,
        "meshar"
    );
}

// SYS-001: an undeclared folder is not a system, even with a backlog.
#[test]
fn undeclared_folders_are_ignored() {
    let dir = meshar();
    let ws = Workspace::open(dir.path()).unwrap();
    assert!(ws.items.iter().all(|i| !i.path.starts_with("experiments")));
    assert!(
        ws.items
            .iter()
            .all(|i| i.id != "TASK-9" && i.id != "XX-001")
    );
}

// STORE-005: Backlog.md decisions are not items; readme files are skipped.
#[test]
fn decisions_are_not_items() {
    let dir = meshar();
    let ws = Workspace::open(dir.path()).unwrap();
    assert!(
        ws.items
            .iter()
            .all(|i| !i.path.to_string_lossy().contains("decisions"))
    );
    assert!(
        ws.items
            .iter()
            .all(|i| i.path.file_name().unwrap() != "readme.md")
    );
}

// SYS-004 scenario
#[test]
fn references_resolve_within_and_across_systems() {
    let dir = meshar();
    let ws = Workspace::open(dir.path()).unwrap();
    let found = |from: &str, r: &str| match ws.resolve(from, r) {
        Resolution::Found(i) => (i.system.clone(), i.title.clone()),
        other => panic!("{r}: {other:?}"),
    };
    assert_eq!(
        found("frontend", "worker:API-003"),
        ("worker".into(), "Contract".into())
    );
    assert_eq!(
        found("frontend", "API-003"),
        ("frontend".into(), "Client side".into())
    );
    assert_eq!(
        found("meshar", "task-1"),
        ("meshar".into(), "Root work".into())
    );
    assert_eq!(
        found("meshar", "worker:TASK-1"),
        ("worker".into(), "Worker work".into())
    );
    assert_eq!(found("worker", "TASK-3"), ("worker".into(), "Gone".into()));
    assert_eq!(
        found("meshar", "0001"),
        ("meshar".into(), "Use Rust".into())
    );
    assert_eq!(ws.resolve("meshar", "API-003"), Resolution::NotFound);
    assert_eq!(
        ws.resolve("meshar", "nope:TASK-1"),
        Resolution::UnknownSystem("nope".into())
    );
}

#[test]
fn duplicate_ids_are_ambiguous() {
    let dir = meshar();
    write(
        dir.path(),
        "worker/backlog/tasks/task-1 - Twin.md",
        &ticket("TASK-1", "Twin"),
    );
    let ws = Workspace::open(dir.path()).unwrap();
    assert!(matches!(ws.resolve("worker", "TASK-1"), Resolution::Ambiguous(v) if v.len() == 2));
}

// STORE-006
#[test]
fn requirement_statuses_are_read() {
    let dir = meshar();
    let ws = Workspace::open(dir.path()).unwrap();
    let statuses: Vec<_> = ws
        .items_of("meshar")
        .filter(|i| i.kind == Kind::Requirement)
        .map(|i| (i.id.as_str(), i.req_status.clone().unwrap()))
        .collect();
    assert_eq!(
        statuses,
        [
            ("SYNC-001", ReqStatus::Approved),
            ("SYNC-002", ReqStatus::Future),
            ("SYNC-003", ReqStatus::Other("draft".into())),
            ("SYNC-004", ReqStatus::Missing),
        ]
    );
}

#[test]
fn problems_are_reported_not_fatal() {
    let dir = meshar();
    write(dir.path(), "docs/specs/nocode.md", "# No code\n");
    write(
        dir.path(),
        "docs/specs/mixed.md",
        &spec("SYNC", "### OTHER-001: Wrong code\nStatus: approved\n"),
    );
    write(dir.path(), "docs/adr/7-bad-name.md", "# Bad\n");
    write(
        dir.path(),
        "backlog/tasks/task-5 - No id.md",
        "---\ntitle: x\n---\n",
    );
    let ws = Workspace::open(dir.path()).unwrap();
    let msgs: Vec<_> = ws
        .problems
        .iter()
        .map(|p| p.path.to_string_lossy().into_owned())
        .collect();
    assert_eq!(msgs.len(), 4, "{:?}", ws.problems);
    assert!(ws.items.iter().any(|i| i.id == "SYNC-001"));
}

#[test]
fn root_is_found_from_a_subfolder() {
    let dir = meshar();
    let sub = dir.path().join("worker/docs/specs");
    assert_eq!(Workspace::find_root(&sub).unwrap(), dir.path());
    assert!(Workspace::open(&dir.path().join("worker")).is_err());
}

// Dogfood: this repository reads cleanly.
#[test]
fn this_repository_opens_cleanly() {
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let ws = Workspace::open(&root).unwrap();
    assert!(ws.problems.is_empty(), "{:?}", ws.problems);
    let reqs: Vec<_> = ws
        .items
        .iter()
        .filter(|i| i.kind == Kind::Requirement)
        .collect();
    assert!(reqs.len() > 70);
    assert!(
        reqs.iter()
            .all(|r| matches!(r.req_status, Some(ReqStatus::Approved | ReqStatus::Future)))
    );
    assert!(
        ws.items
            .iter()
            .any(|i| i.kind == Kind::Ticket && i.id == "TASK-2")
    );
    assert!(
        ws.items
            .iter()
            .any(|i| i.kind == Kind::Adr && i.id == "0012")
    );
}

// STORE-007, SYS-002
#[test]
fn configured_locations_decide_discovery_and_ownership() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    write(
        r,
        "devkit.toml",
        "schema = 1\n[[system]]\nname = \"root\"\npath = \".\"\nbacklog = \"planning\"\n[[system]]\nname = \"worker\"\npath = \"worker\"\nbacklog = \"../planning/worker\"\nspecs = \"spec\"\nadr = \"../decisions/worker\"\ndesign = \"notes\"\n",
    );
    write(
        r,
        "planning/tasks/task-1 - Root.md",
        &ticket("TASK-1", "Root"),
    );
    write(
        r,
        "planning/worker/tasks/task-1 - Worker.md",
        &ticket("TASK-1", "Worker"),
    );
    write(
        r,
        "worker/spec/w.md",
        &spec("WRK", "### WRK-001: A\nStatus: approved\n"),
    );
    write(
        r,
        "decisions/worker/0001-x.md",
        "# 0001. X\nStatus: Accepted\n",
    );
    write(r, "worker/notes/sub/flow.md", "# Flow\n");
    // Defaults of the root system.
    write(
        r,
        "docs/specs/root.md",
        &spec("ROOT", "### ROOT-001: B\nStatus: approved\n"),
    );
    write(r, "docs/design/top.md", "# Top\n");
    // `worker`'s default locations are not read once configured.
    write(
        r,
        "worker/backlog/tasks/task-9 - Lost.md",
        &ticket("TASK-9", "Lost"),
    );
    write(
        r,
        "worker/docs/specs/lost.md",
        &spec("LOST", "### LOST-001: C\nStatus: approved\n"),
    );
    let ws = Workspace::open(r).unwrap();
    assert!(ws.problems.is_empty(), "{:?}", ws.problems);
    assert_eq!(ids(&ws, "root", Kind::Ticket), ["TASK-1"]);
    assert_eq!(ids(&ws, "worker", Kind::Ticket), ["TASK-1"]);
    assert_eq!(ids(&ws, "root", Kind::Requirement), ["ROOT-001"]);
    assert_eq!(ids(&ws, "worker", Kind::Requirement), ["WRK-001"]);
    assert_eq!(ids(&ws, "worker", Kind::Adr), ["0001"]);
    assert_eq!(ids(&ws, "worker", Kind::Design), ["sub/flow"]);
    assert_eq!(ids(&ws, "root", Kind::Design), ["top"]);
    // Nested backlog locations: the deepest wins, outside the system folder too.
    let w = ws.system("worker").unwrap();
    assert_eq!(
        ws.system_of(Path::new("planning/worker/tasks/x.md"))
            .map(|s| &s.name),
        Some(&w.name)
    );
    assert_eq!(
        ws.system_of(Path::new("decisions/worker/0002-y.md"))
            .map(|s| &s.name),
        Some(&w.name)
    );
    assert_eq!(ws.tickets_dir(w), PathBuf::from("planning/worker/tasks"));
}
