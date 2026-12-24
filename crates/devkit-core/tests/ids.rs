//! ID allocation and renumbering.

use devkit_core::renumber::{next_id, plan};
use devkit_core::{Kind, Workspace};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

fn read(root: &Path, rel: &str) -> String {
    fs::read_to_string(root.join(rel)).unwrap()
}

fn ticket(id: &str, extra: &str) -> String {
    format!("---\nid: {id}\ntitle: {id}\n{extra}---\n")
}

/// Every file under `root` with its content.
fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for e in fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                if !p.ends_with(".git") {
                    walk(root, &p, out);
                }
            } else {
                out.insert(
                    p.strip_prefix(root).unwrap().to_path_buf(),
                    fs::read(&p).unwrap(),
                );
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    write(
        r,
        "devkit.toml",
        "schema = 1\n[[system]]\nname = \"app\"\npath = \".\"\n[[system]]\nname = \"worker\"\npath = \"worker\"\n",
    );
    write(r, "backlog/tasks/task-1 - One.md", &ticket("TASK-1", ""));
    write(
        r,
        "backlog/tasks/task-2 - Two.md",
        &ticket(
            "TASK-2",
            "dependencies:\n  - TASK-1\nrelations:\n  - changes AUTH-001\n",
        ),
    );
    write(
        r,
        "backlog/completed/task-5 - Five.md",
        &ticket("TASK-5", ""),
    );
    write(
        r,
        "docs/specs/auth.md",
        "---\ncode: AUTH\n---\n# Auth\n\n### AUTH-001: Lockout\nStatus: approved\n\n### AUTH-002: Detail\nStatus: approved\nRefines: AUTH-001\n\n### AUTH-007: Gap\nStatus: approved\n",
    );
    write(
        r,
        "docs/design/login.md",
        "# Login\nSpecs: AUTH-001, AUTH-002\n\nAUTH-001 in prose stays.\n",
    );
    write(
        r,
        "tests/auth.rs",
        "// AUTH-001\nfn t() { \"AUTH-0010\"; }\n",
    );
    write(
        r,
        "docs/adr/0001-first.md",
        "# 0001. First\nStatus: Superseded by 0002\n",
    );
    write(
        r,
        "docs/adr/0002-second.md",
        "# 0002. Second\nStatus: Accepted\nSupersedes: 0001\n",
    );
    write(
        r,
        "worker/docs/specs/auth.md",
        "---\ncode: AUTH\n---\n# W\n\n### AUTH-001: Worker's own\nStatus: approved\n",
    );
    write(
        r,
        "worker/tests/t.rs",
        "// AUTH-001 is the worker's; app:AUTH-001 is the app's\n",
    );
    dir
}

// IDS-001, IDS-002: highest plus one, completed and archived included, gaps kept.
#[test]
fn next_is_highest_plus_one() {
    let r = repo();
    let d = r.path();
    let ws = Workspace::open(d).unwrap();
    assert_eq!(next_id(&ws, "app", Kind::Ticket, None).unwrap(), "TASK-6");
    assert_eq!(
        next_id(&ws, "app", Kind::Requirement, Some("auth")).unwrap(),
        "AUTH-008"
    );
    assert_eq!(
        next_id(&ws, "app", Kind::Requirement, Some("NEW")).unwrap(),
        "NEW-001"
    );
    assert_eq!(next_id(&ws, "app", Kind::Adr, None).unwrap(), "0003");
    assert_eq!(
        next_id(&ws, "worker", Kind::Ticket, None).unwrap(),
        "TASK-1"
    );
    assert!(next_id(&ws, "app", Kind::Requirement, None).is_err());
    write(
        d,
        "backlog/archive/tasks/task-9 - Nine.md",
        &ticket("TASK-9", ""),
    );
    let ws = Workspace::open(d).unwrap();
    assert_eq!(next_id(&ws, "app", Kind::Ticket, None).unwrap(), "TASK-10");
}

fn renumber(
    d: &Path,
    system: &str,
    id: &str,
    rewrite: &[&str],
) -> devkit_core::renumber::Renumbering {
    let ws = Workspace::open(d).unwrap();
    let n = ws.indices(system, id).unwrap()[0];
    let rewrite: Vec<PathBuf> = rewrite.iter().map(PathBuf::from).collect();
    let p = plan(&ws, n, &rewrite).unwrap();
    ws.write_all(&p.changes).unwrap();
    p
}

// IDS-003: a requirement and every kind of reference to it, across systems.
#[test]
fn renumber_requirement_rewrites_references() {
    let r = repo();
    let d = r.path();
    let p = renumber(d, "app", "AUTH-001", &[]);
    assert_eq!((p.old.as_str(), p.new.as_str()), ("AUTH-001", "AUTH-008"));
    let spec = read(d, "docs/specs/auth.md");
    assert!(
        spec.contains("### AUTH-008: Lockout\n") && spec.contains("Refines: AUTH-008\n"),
        "{spec}"
    );
    assert_eq!(
        read(d, "docs/design/login.md"),
        "# Login\nSpecs: AUTH-008, AUTH-002\n\nAUTH-001 in prose stays.\n"
    );
    assert_eq!(
        read(d, "tests/auth.rs"),
        "// AUTH-008\nfn t() { \"AUTH-0010\"; }\n"
    );
    assert!(read(d, "backlog/tasks/task-2 - Two.md").contains("  - changes AUTH-008\n"));
    assert_eq!(
        read(d, "worker/tests/t.rs"),
        "// AUTH-001 is the worker's; app:AUTH-008 is the app's\n"
    );
    assert!(read(d, "worker/docs/specs/auth.md").contains("### AUTH-001: Worker's own"));
    let ws = Workspace::open(d).unwrap();
    let n = ws.indices("app", "AUTH-008").unwrap()[0];
    assert_eq!(
        ws.links(n).len(),
        5,
        "refined by, covered by, changed by, verified by twice"
    );
    assert!(
        ws.relations
            .iter()
            .all(|r| !matches!(&r.to, devkit_core::End::Missing(_)))
    );
}

// IDS-003 for an ADR: file name, heading, Supersedes and Superseded by.
#[test]
fn renumber_adr() {
    let r = repo();
    let d = r.path();
    let p = renumber(d, "app", "0001", &[]);
    assert_eq!(
        p.moved.as_ref().unwrap().1,
        Path::new("docs/adr/0003-first.md")
    );
    assert!(!d.join("docs/adr/0001-first.md").exists());
    assert!(
        read(d, "docs/adr/0003-first.md")
            .starts_with("# 0003. First\nStatus: Superseded by 0002\n")
    );
    assert!(read(d, "docs/adr/0002-second.md").contains("Supersedes: 0003\n"));
    let p = renumber(d, "app", "0002", &[]);
    assert_eq!(p.new, "0004");
    assert!(read(d, "docs/adr/0003-first.md").contains("Status: Superseded by 0004\n"));
}

// IDS-003: every link to the ADR in a design document, also when another ADR
// shares the number; links to that one stay.
#[test]
fn renumber_adr_rewrites_links() {
    let theirs = "[ADR 0001](../adr/0001-other.md)";
    let text = |cites: &str, n: &str| {
        format!(
            "# Links\nCites: {cites}\n\nSee [ADR {n}](../adr/{n}-first.md), {theirs}.\r\n\n\
             [why {n} beat 10001](../adr/{n}-first.md#context \"T\"), 0001.\n"
        )
    };
    for rewrite in [&[][..], &[PathBuf::from("docs/design/links.md")]] {
        let r = repo();
        let d = r.path();
        write(
            d,
            "docs/adr/0001-other.md",
            "# 0001. Other\nStatus: Accepted\n",
        );
        write(d, "docs/design/links.md", &text("0001", "0001"));
        let ws = Workspace::open(d).unwrap();
        let n = ws
            .items
            .iter()
            .position(|i| i.path.ends_with("0001-first.md"))
            .unwrap();
        let p = plan(&ws, n, rewrite).unwrap();
        ws.write_all(&p.changes).unwrap();
        // only the header line cannot be told apart
        let cites = if rewrite.is_empty() { "0001" } else { "0003" };
        assert_eq!(read(d, "docs/design/links.md"), text(cites, "0003"));
        assert_eq!(
            p.updated.iter().filter(|f| f.ends_with("links.md")).count(),
            1
        );
        let listed = p.ambiguous.iter().filter(|(f, _)| f.ends_with("links.md"));
        assert_eq!(listed.count(), usize::from(rewrite.is_empty()));
    }
}

// IDS-003, LINK-007: a link may percent-encode the file name.
#[test]
fn renumber_adr_rewrites_encoded_links() {
    let r = repo();
    let d = r.path();
    write(
        d,
        "docs/adr/0003-min övrig.md",
        "# 0003. Min\nStatus: Accepted\n",
    );
    let text = |n: &str| format!("# E\n\n[ADR {n}](../adr/{n}-min%20%C3%B6vrig.md)\n");
    write(d, "docs/design/enc.md", &text("0003"));
    write(
        d,
        "docs/adr/0004-last.md",
        "# 0004. Last\nStatus: Accepted\n",
    );
    renumber(d, "app", "0003", &[]);
    assert_eq!(read(d, "docs/design/enc.md"), text("0005"));
    let ws = Workspace::open(d).unwrap();
    let n = ws.indices("app", "0005").unwrap()[0];
    assert_eq!(ws.links(n).len(), 1, "still cited");
}

// IDS-003 scenario: collision after merge; IDS-004: notes, commits untouched.
#[test]
fn collision_after_merge() {
    let r = repo();
    let d = r.path();
    write(d, "backlog/tasks/task-5 - Ours.md", &ticket("TASK-5", ""));
    write(
        d,
        "backlog/tasks/task-6 - Uses ours.md",
        &ticket("TASK-6", "dependencies:\n  - TASK-5\n"),
    );
    write(
        d,
        "backlog/tasks/task-7 - Uses theirs.md",
        &ticket("TASK-7", "parent_task_id: TASK-5\n"),
    );
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .args(args)
            .current_dir(d)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };
    git(&["init", "-q"]);
    git(&["config", "user.email", "t@example.com"]);
    git(&["config", "user.name", "T"]);
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "merge\n\nTask: TASK-5"]);
    let head = git(&["rev-parse", "HEAD"]);
    let theirs = read(d, "backlog/completed/task-5 - Five.md");

    let ws = Workspace::open(d).unwrap();
    let ours = ws
        .items
        .iter()
        .position(|i| i.path == Path::new("backlog/tasks/task-5 - Ours.md"))
        .unwrap();
    let p = plan(
        &ws,
        ours,
        &[PathBuf::from("backlog/tasks/task-6 - Uses ours.md")],
    )
    .unwrap();
    ws.write_all(&p.changes).unwrap();

    assert_eq!(p.new, "TASK-8");
    let moved = read(d, "backlog/tasks/task-8 - Ours.md");
    assert!(moved.starts_with("---\nid: TASK-8\n"), "{moved}");
    assert!(moved.contains("Renumbered: TASK-5 -> TASK-8 ("), "{moved}");
    assert!(read(d, "backlog/tasks/task-6 - Uses ours.md").contains("  - TASK-8\n"));
    assert!(read(d, "backlog/tasks/task-7 - Uses theirs.md").contains("parent_task_id: TASK-5\n"));
    assert_eq!(read(d, "backlog/completed/task-5 - Five.md"), theirs);
    assert_eq!(
        p.ambiguous,
        [(PathBuf::from("backlog/tasks/task-7 - Uses theirs.md"), 1)]
    );
    assert_eq!(
        git(&["rev-parse", "HEAD"]),
        head,
        "no commit made or rewritten"
    );
    assert_eq!(
        git(&["log", "--format=%B", "-1"]).trim(),
        "merge\n\nTask: TASK-5"
    );
}

// TASK-7 AC #5: a failure while swapping files in leaves every file as it was.
#[test]
fn renumber_is_all_or_nothing() {
    let r = repo();
    let d = r.path();
    let before = snapshot(d);
    let ws = Workspace::open(d).unwrap();
    let n = ws.indices("app", "AUTH-001").unwrap()[0];
    let p = plan(&ws, n, &[]).unwrap();
    assert!(p.changes.len() >= 5);
    for fail_at in [0, 2, p.changes.len() - 1] {
        assert!(ws.write_all_failing_at(&p.changes, Some(fail_at)).is_err());
        assert_eq!(snapshot(d), before, "failing at change {fail_at}");
    }
    // A file changed after planning stops the write before anything moves.
    write(d, "tests/auth.rs", "// edited meanwhile\n");
    let edited = snapshot(d);
    assert!(ws.write_all(&p.changes).is_err());
    assert_eq!(snapshot(d), edited);
}
