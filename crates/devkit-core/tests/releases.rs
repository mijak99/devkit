//! Releases over a two-system repository with tags.

use devkit_core::Workspace;
use devkit_core::releases::{class, composite, release, versions};
use std::fs;
use std::path::Path;
use std::process::Command;

fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

fn git(r: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(args)
        .current_dir(r)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Writes `file` and commits it with `message`.
fn commit(r: &Path, file: &str, text: &str, message: &str) {
    write(r, file, text);
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "-m", message]);
}

fn ticket(id: &str, label: &str, milestone: &str) -> String {
    let m = if milestone.is_empty() {
        String::new()
    } else {
        format!("milestone: {milestone}\n")
    };
    format!("---\nid: {id}\ntitle: T{id}\nstatus: Done\nlabels:\n  - {label}\n{m}---\n")
}

const SPEC: &str = "---\ncode: AUTH\n---\n# Auth\n\n### AUTH-001: One\nStatus: approved\n\n### AUTH-002: Two\nStatus: approved\nText.\n";

fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    write(
        r,
        "devkit.toml",
        "schema = 1\n[[system]]\nname = \"app\"\npath = \".\"\ntag = \"v{version}\"\n[[system]]\nname = \"worker\"\npath = \"worker\"\ntag = \"worker/v{version}\"\n[[system]]\nname = \"untagged\"\npath = \"untagged\"\n",
    );
    write(
        r,
        "backlog/milestones/m-1 - next.md",
        "---\nid: m-1\ntitle: \"1.1.0\"\n---\n",
    );
    write(
        r,
        "backlog/tasks/task-1 - A.md",
        &ticket("TASK-1", "feat", "m-1"),
    );
    write(
        r,
        "backlog/tasks/task-2 - B.md",
        &ticket("TASK-2", "fix", "1.1.0"),
    );
    write(
        r,
        "backlog/tasks/task-3 - C.md",
        &ticket("TASK-3", "feat", "m-1"),
    );
    write(
        r,
        "backlog/tasks/task-4 - D.md",
        &ticket("TASK-4", "chore", ""),
    );
    write(
        r,
        "backlog/tasks/task-5 - E.md",
        &ticket("TASK-5", "feat", "").replace("status: Done", "status: In Progress"),
    );
    write(r, "docs/specs/auth.md", SPEC);
    write(r, "worker/src/w.rs", "\n");
    git(r, &["init", "-q"]);
    git(r, &["config", "user.email", "t@example.com"]);
    git(r, &["config", "user.name", "T"]);
    commit(r, "src/a.rs", "0", "start");
    git(r, &["tag", "v1.0.0"]);
    git(r, &["tag", "worker/v1.0.0"]);
    git(r, &["tag", "v0.9.0"]);
    commit(
        r,
        "src/a.rs",
        "1",
        "feat: one\n\nTask: TASK-1\nReq: AUTH-001",
    );
    commit(
        r,
        "docs/specs/auth.md",
        &SPEC.replace("Text.", "Text, fixed."),
        "fix: two\n\nTask: TASK-2",
    );
    commit(
        r,
        "worker/src/w.rs",
        "w",
        "feat: worker side\n\nTask: app:TASK-3",
    );
    commit(r, "src/b.rs", "b", "chore: misc\n\nTask: TASK-4");
    commit(r, "src/c.rs", "c", "docs: no ticket");
    commit(
        r,
        "backlog/tasks/task-3 - C.md",
        &(ticket("TASK-3", "feat", "m-1") + "Edited.\n"),
        "chore(backlog): update TASK-3\n\nTask: TASK-3",
    );
    // git quotes such a name unless asked for raw paths.
    commit(
        r,
        "backlog/docs/Sök på svenska.md",
        "x",
        "chore(backlog): notes\n\nTask: TASK-3",
    );
    commit(
        r,
        "src/e.rs",
        "e",
        "feat: half\n\nTask: TASK-5\nReq: AUTH-001",
    );
    git(r, &["tag", "v1.1.0"]);
    commit(r, "src/d.rs", "d", "feat: later\n\nTask: TASK-3");
    dir
}

fn ids(ws: &Workspace, v: impl IntoIterator<Item = usize>) -> Vec<String> {
    let mut out: Vec<String> = v.into_iter().map(|i| ws.items[i].id.clone()).collect();
    out.sort();
    out
}

// REL-001, REL-002, REL-003, REL-008
#[test]
fn tagged_release_counts_the_systems_commits() {
    let r = repo();
    let ws = Workspace::open(r.path()).unwrap();
    let rel = release(&ws, "app", "1.1.0", None).unwrap();
    assert_eq!(
        (rel.tag.as_str(), rel.tagged, rel.previous.as_deref()),
        ("v1.1.0", true, Some("v1.0.0"))
    );
    let subjects: Vec<&str> = rel.commits.iter().map(|c| c.subject.as_str()).collect();
    assert_eq!(
        subjects,
        [
            "feat: one",
            "fix: two",
            "chore: misc",
            "docs: no ticket",
            "feat: half"
        ],
        "neither the worker commit nor the backlog-only one is app's"
    );
    assert_eq!(
        ids(&ws, rel.partial.keys().copied()),
        ["TASK-5"],
        "not Done; TASK-3, named only by backlog commits, is not among them"
    );
    let half = &rel.partial[&ws.indices("app", "TASK-5").unwrap()[0]];
    assert_eq!(ids(&ws, half.iter().copied()), ["AUTH-001"]);
    assert_eq!(
        ids(&ws, rel.shipped.keys().copied()),
        ["TASK-1", "TASK-2", "TASK-4"]
    );
    let reqs = |t: &str| {
        ids(
            &ws,
            rel.shipped[&ws.indices("app", t).unwrap()[0]]
                .iter()
                .copied(),
        )
    };
    assert_eq!(reqs("TASK-1"), ["AUTH-001"]);
    assert_eq!(
        reqs("TASK-2"),
        ["AUTH-002"],
        "from the spec section the commit changed"
    );
    assert!(reqs("TASK-4").is_empty());
    assert_eq!(
        ids(&ws, rel.planned.iter().copied()),
        ["TASK-1", "TASK-2", "TASK-3"]
    );
    let t2 = ws.indices("app", "TASK-2").unwrap()[0];
    assert_eq!(class(&ws, t2), "fix");
    // REL-004, REL-005: what notes and diff list, shared by the CLI and the web.
    let list = |v: &[usize]| {
        v.iter()
            .map(|t| ws.items[*t].id.as_str())
            .collect::<Vec<_>>()
    };
    let groups: Vec<(&str, Vec<&str>)> =
        rel.groups(&ws).iter().map(|(c, t)| (*c, list(t))).collect();
    assert_eq!(
        groups,
        [
            ("feat", vec!["TASK-1"]),
            ("fix", vec!["TASK-2"]),
            ("chore", vec!["TASK-4"])
        ]
    );
    let (missing, extra) = rel.diff(&ws);
    assert_eq!(
        (list(&missing), list(&extra)),
        (vec!["TASK-3"], vec!["TASK-4"])
    );
    assert_eq!(versions(&ws, "app").unwrap(), ["1.1.0", "1.0.0", "0.9.0"]);
    assert_eq!(versions(&ws, "worker").unwrap(), ["1.0.0"]);
    assert!(versions(&ws, "untagged").is_err());
}

// REL-002 with --milestone; REL-003 up to HEAD and for another system.
#[test]
fn untagged_releases_and_milestone_override() {
    let r = repo();
    let ws = Workspace::open(r.path()).unwrap();
    let next = release(&ws, "app", "1.2.0", None).unwrap();
    assert_eq!(
        (next.tagged, next.previous.as_deref()),
        (false, Some("v1.1.0"))
    );
    assert_eq!(ids(&ws, next.shipped.keys().copied()), ["TASK-3"]);
    assert!(next.planned.is_empty());
    let by_id = release(&ws, "app", "1.1.0", Some("m-1")).unwrap();
    assert_eq!(
        ids(&ws, by_id.planned.iter().copied()),
        ["TASK-1", "TASK-2", "TASK-3"],
        "TASK-2 names m-1 by its title"
    );
    let worker = release(&ws, "worker", "1.1.0", None).unwrap();
    assert_eq!(worker.previous.as_deref(), Some("worker/v1.0.0"));
    assert_eq!(worker.commits.len(), 1);
    assert_eq!(
        ws.items[*worker.shipped.keys().next().unwrap()].system,
        "app"
    );
    let err = release(&ws, "untagged", "1.0.0", None).unwrap_err();
    assert!(err.contains("no `tag` pattern"), "{err}");
}

// REL-006: shown as written, never validated.
#[test]
fn composite_release_files() {
    let r = repo();
    let d = r.path();
    write(
        d,
        "worker/releases/2026-q4.toml",
        "# platform release\napp = \"1.1.0\"\nworker = \"9.9.9\"\nghost = '0.1'\n",
    );
    let ws = Workspace::open(d).unwrap();
    let c = composite(&ws, "worker", "2026-q4").unwrap();
    assert_eq!(c.path, Path::new("worker/releases/2026-q4.toml"));
    let entries: Vec<(&str, &str)> = c
        .entries
        .iter()
        .map(|(s, v)| (s.as_str(), v.as_str()))
        .collect();
    assert_eq!(
        entries,
        [("app", "1.1.0"), ("worker", "9.9.9"), ("ghost", "0.1")]
    );
    assert!(composite(&ws, "worker", "missing").is_err());
}
