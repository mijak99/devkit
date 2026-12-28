//! Commits as items: references, resolution by changed paths, provenance.

use devkit_core::check::{Options, check};
use devkit_core::commits::references;
use devkit_core::{End, Kind, Workspace};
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

fn commit(r: &Path, message: &str) {
    // Each commit changes a file of the app system, as real commits do.
    let n = fs::read_dir(r).unwrap().count();
    write(r, "src/change.rs", &format!("// {n} {message}\n"));
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "--allow-empty", "-m", message]);
}

const SPEC: &str = "---\ncode: AUTH\n---\n# Auth\n\n### AUTH-001: One\nStatus: approved\nFirst.\n\n### AUTH-002: Two\nStatus: approved\nSecond.\n";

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
        "---\nid: TASK-1\ntitle: App one\n---\n",
    );
    write(
        r,
        "backlog/tasks/task-2 - Two.md",
        "---\nid: TASK-2\ntitle: Two\n---\n\n## Implementation Notes\n\n<!-- SECTION:NOTES:BEGIN -->\nRenumbered: TASK-9 -> TASK-2 (2026-11-12)\n<!-- SECTION:NOTES:END -->\n",
    );
    write(
        r,
        "worker/backlog/tasks/task-1 - W.md",
        "---\nid: TASK-1\ntitle: Worker one\n---\n",
    );
    write(r, "docs/specs/auth.md", SPEC);
    write(r, "docs/adr/0001-a.md", "# 0001. A\nStatus: Accepted\n");
    write(r, "docs/design/login.md", "# Login\n");
    git(r, &["init", "-q"]);
    git(r, &["config", "user.email", "t@example.com"]);
    git(r, &["config", "user.name", "T"]);
    commit(r, "chore: start [TASK-1]");
    dir
}

/// The workspace with history, and the links of `system:id` as
/// `name kind:id`, sorted.
fn links(d: &Path, system: &str, id: &str) -> Vec<String> {
    let mut ws = Workspace::open(d).unwrap();
    ws.add_history().unwrap();
    let n = ws.indices(system, id).unwrap()[0];
    let mut v: Vec<String> = ws
        .links(n)
        .iter()
        .map(|l| match l.other {
            End::Item(i) => format!(
                "{} {}:{}",
                l.name,
                ws.items[*i].kind.name(),
                ws.items[*i].title
            ),
            End::Missing(m) => format!("{} ?{m}", l.name),
        })
        .collect();
    v.sort();
    v
}

// GIT-001, GIT-004
#[test]
fn trailers_and_subjects_implement() {
    let r = repo();
    let d = r.path();
    commit(d, "feat: by subject [TASK-1] [AUTH-001] [skip ci]");
    commit(
        d,
        "feat: by trailer\n\nTask: TASK-1\nReq: AUTH-002, AUTH-001\nADR: 0001",
    );
    assert_eq!(
        links(d, "app", "TASK-1"),
        [
            "implemented by commit:feat: by subject [TASK-1] [AUTH-001] [skip ci]",
            "implemented by commit:feat: by trailer",
        ]
    );
    assert_eq!(
        links(d, "app", "AUTH-002"),
        ["implemented by commit:feat: by trailer"]
    );
    assert_eq!(
        links(d, "app", "0001"),
        ["implemented by commit:feat: by trailer"]
    );
}

// GIT-002: unqualified references resolve where the changed files are.
#[test]
fn references_resolve_by_changed_paths() {
    let r = repo();
    let d = r.path();
    let ws = Workspace::open(d).unwrap();
    let title =
        |refs: &[devkit_core::commits::Reference]| ws.items[refs[0].targets[0]].title.clone();
    let worker = references(&ws, "fix: w\n\nTask: TASK-1", &["worker/src/x.rs".into()]);
    assert_eq!(
        (title(&worker), worker[0].problem.clone()),
        ("Worker one".into(), None)
    );
    let app = references(&ws, "fix: a\n\nTask: TASK-1", &["src/x.rs".into()]);
    assert_eq!(title(&app), "App one");
    let both = references(
        &ws,
        "fix: b\n\nTask: TASK-1",
        &["src/x.rs".into(), "worker/src/x.rs".into()],
    );
    assert!(both[0].targets.is_empty());
    assert_eq!(
        both[0].problem.as_deref(),
        Some("`TASK-1` must be written system:ID, as the commit changes files in app, worker")
    );
    let qualified = references(
        &ws,
        "fix: b\n\nTask: worker:TASK-1",
        &["src/x.rs".into(), "worker/src/x.rs".into()],
    );
    assert_eq!(
        (title(&qualified), qualified[0].problem.clone()),
        ("Worker one".into(), None)
    );
    // An ID a ticket was renumbered from still resolves to it (IDS-004).
    let old = references(&ws, "fix: old\n\nTask: TASK-9", &["src/x.rs".into()]);
    assert_eq!((title(&old), old[0].problem.clone()), ("Two".into(), None));
    let unknown = references(&ws, "fix\n\nTask: nope:TASK-1", &[]);
    assert!(
        unknown[0]
            .problem
            .as_deref()
            .unwrap()
            .contains("unknown system `nope`")
    );
}

// GIT-005: a Task: ticket changes the documents whose text the commit changes.
#[test]
fn tickets_change_the_documents_their_commits_change() {
    let r = repo();
    let d = r.path();
    write(
        d,
        "docs/specs/auth.md",
        &SPEC.replace("Second.", "Second, revised."),
    );
    write(d, "docs/design/login.md", "# Login\n\nMore.\n");
    commit(d, "docs: revise\n\nTask: TASK-2");
    write(
        d,
        "docs/specs/auth.md",
        &SPEC
            .replace("Second.", "Second, revised.")
            .replace("### AUTH-001: One\n", "### AUTH-001: One again\n"),
    );
    commit(d, "docs: rename\n\nTask: TASK-1");
    assert_eq!(
        links(d, "app", "TASK-2"),
        [
            "changes design:Login",
            "changes requirement:Two",
            "implemented by commit:docs: revise"
        ]
    );
    let one = links(d, "app", "TASK-1");
    assert!(
        one.contains(&"changes requirement:One again".to_string()),
        "{one:?}"
    );
    assert!(
        !one.contains(&"changes requirement:Two".to_string()),
        "{one:?}"
    );
}

// GIT-005 for a devkit root below the repository's, a file name with a space
// and a letter outside ASCII, text that reads like a diff, and a spec that a
// later commit deletes and another restores.
#[test]
fn changed_requirements_in_awkward_files() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let d = &top.join("sub");
    write(
        d,
        "devkit.toml",
        "schema = 1\n[[system]]\nname = \"app\"\npath = \".\"\n",
    );
    for n in 1..=4 {
        let text = format!("---\nid: TASK-{n}\ntitle: T{n}\n---\n");
        write(d, &format!("backlog/tasks/task-{n} - T.md"), &text);
    }
    let spec = "docs/specs/väg auth.md";
    write(d, spec, SPEC);
    git(top, &["init", "-q"]);
    git(top, &["config", "user.email", "t@example.com"]);
    git(top, &["config", "user.name", "T"]);
    commit(d, "chore: start\n\nTask: TASK-1");
    let diff_like = "First.\n++ b/x\n@@ -1 +1 @@\n-- a/x\n";
    let first = SPEC.replace("First.\n", diff_like);
    write(d, spec, &first);
    commit(d, "docs: first\n\nTask: TASK-2");
    // Without a line feed at the end, which git remarks on in the diff.
    let second = first.replace("Second.\n", "Second, revised.");
    write(d, spec, &second);
    commit(d, "docs: second\n\nTask: TASK-3");
    fs::remove_file(d.join(spec)).unwrap();
    commit(d, "docs: drop\n\nTask: TASK-4");
    write(d, spec, &second);
    commit(d, "docs: restore");

    let changed = |id: &str| -> Vec<String> {
        let all = links(d, "app", id);
        all.into_iter()
            .filter(|l| l.starts_with("changes"))
            .collect()
    };
    let (one, two) = ("changes requirement:One", "changes requirement:Two");
    assert_eq!(changed("TASK-1"), [one, two], "the first commit");
    assert_eq!(changed("TASK-2"), [one]);
    assert_eq!(changed("TASK-3"), [two]);
    assert!(changed("TASK-4").is_empty(), "a deleted file has no text");

    // An object git cannot read costs only the commits that need it.
    let out = Command::new("git")
        .args(["rev-parse", &format!("HEAD~3:./{spec}")])
        .current_dir(d)
        .output()
        .unwrap();
    let blob = String::from_utf8(out.stdout).unwrap();
    let (folder, name) = blob.trim().split_at(2);
    let object = top.join(".git/objects").join(folder).join(name);
    fs::rename(&object, top.join("gone")).unwrap();
    assert_eq!(changed("TASK-1"), [one, two]);
    assert!(changed("TASK-2").is_empty());
}

// History is read on request, and its dangling references are not CHECK-002 errors.
#[test]
fn history_is_opt_in_and_not_checked_for_dangling() {
    let r = repo();
    let d = r.path();
    commit(d, "feat: gone\n\nTask: TASK-404");
    let mut ws = Workspace::open(d).unwrap();
    assert!(ws.items.iter().all(|i| i.kind != Kind::Commit));
    ws.add_history().unwrap();
    assert_eq!(
        ws.items.iter().filter(|i| i.kind == Kind::Commit).count(),
        2
    );
    assert!(
        ws.relations
            .iter()
            .any(|r| r.to == End::Missing("TASK-404".into()))
    );
    assert!(
        check(&ws, &Options::default())
            .iter()
            .all(|f| f.rule != "CHECK-002")
    );
}
