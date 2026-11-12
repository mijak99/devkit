//! The index gives what reading the files gives, and trace and matrix over it.

use devkit_core::{End, Kind, Workspace};
use devkit_index::{Dir, matrix, open, trace};
use std::fs;
use std::path::Path;

fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    write(
        r,
        "devkit.toml",
        "schema = 1\n[[system]]\nname = \"app\"\npath = \".\"\n[[system]]\nname = \"worker\"\npath = \"worker\"\n",
    );
    write(
        r,
        "backlog/tasks/task-1 - One.md",
        "---\nid: TASK-1\ntitle: One\nstatus: To Do\ndependencies:\n  - TASK-2\nrelations:\n  - changes AUTH-001\n---\n",
    );
    write(
        r,
        "backlog/tasks/task-2 - Two.md",
        "---\nid: TASK-2\ntitle: Two\nrelations:\n  - blocked by worker:TASK-1\n---\n",
    );
    write(
        r,
        "worker/backlog/tasks/task-1 - W.md",
        "---\nid: TASK-1\ntitle: W\n---\n",
    );
    write(
        r,
        "docs/specs/auth.md",
        "---\ncode: AUTH\n---\n# Auth\n\n### AUTH-001: Parent\nStatus: approved\n\n### AUTH-002: Child\nStatus: approved\nRefines: AUTH-001\n\n### AUTH-003: Untested\nStatus: approved\n\n### AUTH-004: Later\nStatus: future\n",
    );
    write(r, "tests/auth.rs", "// AUTH-002 AUTH-004\n");
    dir
}

/// Everything a command sees, in a comparable form.
fn snapshot(ws: &Workspace) -> String {
    format!("{:#?}\n{:#?}\n{:#?}", ws.items, ws.relations, ws.problems)
}

fn find(ws: &Workspace, system: &str, id: &str) -> usize {
    ws.indices(system, id).unwrap()[0]
}

// ADR 0006: the index is a cache; with it, without it, cold or warm, after
// edits, deletions and configuration changes, the workspace is the same.
#[test]
fn index_gives_what_the_files_give() {
    let r = repo();
    let d = r.path();
    let fresh = || snapshot(&Workspace::open(d).unwrap());
    assert_eq!(snapshot(&open(d).unwrap()), fresh(), "cold");
    assert!(d.join(".devkit/index.db").is_file());
    assert_eq!(snapshot(&open(d).unwrap()), fresh(), "warm");

    write(
        d,
        "backlog/tasks/task-2 - Two.md",
        "---\nid: TASK-2\ntitle: Two renamed\nstatus: Done\n---\n",
    );
    write(
        d,
        "backlog/tasks/task-3 - Three.md",
        "---\nid: TASK-3\ntitle: Three\n---\n",
    );
    fs::remove_file(d.join("tests/auth.rs")).unwrap();
    assert_eq!(snapshot(&open(d).unwrap()), fresh(), "after edits");

    let toml = fs::read_to_string(d.join("devkit.toml")).unwrap();
    write(
        d,
        "devkit.toml",
        &toml.replace("path = \".\"\n", "path = \".\"\ntests = [\"none\"]\n"),
    );
    assert_eq!(
        snapshot(&open(d).unwrap()),
        fresh(),
        "after a configuration change"
    );

    fs::remove_dir_all(d.join(".devkit")).unwrap();
    assert_eq!(
        snapshot(&open(d).unwrap()),
        fresh(),
        "after deleting .devkit"
    );
}

// TRACE-001: both directions, transitively to the depth, across systems.
#[test]
fn trace_follows_relations_to_depth() {
    let r = repo();
    let ws = open(r.path()).unwrap();
    let t1 = find(&ws, "app", "TASK-1");
    let shown = |depth| {
        trace(&ws, t1, depth)
            .iter()
            .map(|s| {
                let to = match &s.to {
                    End::Item(i) => format!("{}:{}", ws.items[*i].system, ws.items[*i].id),
                    End::Missing(m) => m.clone(),
                };
                format!("{}{:?} {} {to}", " ".repeat(s.depth), s.dir, s.name)
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        shown(1),
        [" Out changes app:AUTH-001", " In blocked by app:TASK-2"]
    );
    assert_eq!(
        shown(3),
        [
            " Out changes app:AUTH-001",
            " In blocked by app:TASK-2",
            "  In blocked by worker:TASK-1",
        ]
    );
    let steps = trace(&ws, t1, 3);
    assert_eq!(steps[2].parent, Some(1));
    assert_eq!(steps[2].dir, Dir::In);
}

// TRACE-002, including the "requirement without test" scenario.
#[test]
fn matrix_lists_targets_and_gaps() {
    let r = repo();
    let ws = open(r.path()).unwrap();
    let rows = |future| {
        matrix(&ws, Kind::Requirement, Kind::Test, future)
            .iter()
            .map(|row| {
                let hits: Vec<_> = row
                    .hits
                    .iter()
                    .map(|h| {
                        let path: Vec<_> = h
                            .path
                            .iter()
                            .map(|(n, i)| format!("{n} {}", ws.items[*i].id))
                            .collect();
                        path.join(" > ")
                    })
                    .collect();
                format!("{}: {}", ws.items[row.source].id, hits.join("; "))
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        rows(false),
        [
            "AUTH-001: refined by AUTH-002 > verified by tests/auth.rs",
            "AUTH-002: verified by tests/auth.rs",
            "AUTH-003: ",
        ]
    );
    assert_eq!(rows(true).len(), 4);
    assert_eq!(rows(true)[3], "AUTH-004: verified by tests/auth.rs");
    // The ticket changes AUTH-001, but a requirement does not reach tickets
    // through another ticket's dependencies.
    let tickets = matrix(&ws, Kind::Requirement, Kind::Ticket, false);
    let auth1 = tickets
        .iter()
        .find(|r| ws.items[r.source].id == "AUTH-001")
        .unwrap();
    assert_eq!(auth1.hits.len(), 1);
}
