//! Releases over a two-system repository with tags.

use devkit_core::Workspace;
use devkit_core::releases::{class, composite, create, message, release, suggest, versions};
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

// REL-001, REL-003, REL-004, REL-008, REL-010
#[test]
fn tagged_release_counts_the_systems_commits() {
    let r = repo();
    let ws = Workspace::open(r.path()).unwrap();
    let rel = release(&ws, "app", Some("1.1.0")).unwrap();
    assert_eq!(
        (rel.tag.as_deref(), rel.previous.as_deref()),
        (Some("v1.1.0"), Some("v1.0.0"))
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
    let t2 = ws.indices("app", "TASK-2").unwrap()[0];
    assert_eq!(class(&ws, t2), "fix");
    // REL-004: what notes list, shared by the CLI and the web.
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
    let notes = rel.notes(&ws);
    assert!(
        notes.starts_with("## feat\n\n- TASK-1 TTASK-1 (AUTH-001)\n\n## fix\n"),
        "{notes}"
    );
    assert!(
        notes.contains("\n## Partly included\n\n- TASK-5 TTASK-5 (AUTH-001)\n"),
        "{notes}"
    );
    assert!(
        notes.ends_with(" docs: no ticket\n") && notes.contains("## Commits without a ticket"),
        "{notes}"
    );
    assert_eq!(versions(&ws, "app").unwrap(), ["1.1.0", "1.0.0", "0.9.0"]);
    assert_eq!(versions(&ws, "worker").unwrap(), ["1.0.0"]);
    assert!(versions(&ws, "untagged").is_err());
    let err = release(&ws, "app", Some("9.9.9")).unwrap_err();
    assert!(err.contains("no release `9.9.9`"), "{err}");
}

// REL-009, REL-003 for another system, REL-014.
#[test]
fn unreleased_changes_and_saved_notes() {
    let r = repo();
    let ws = Workspace::open(r.path()).unwrap();
    let next = release(&ws, "app", None).unwrap();
    assert_eq!((next.version.as_deref(), next.tag.as_deref()), (None, None));
    assert_eq!(next.previous.as_deref(), Some("v1.1.0"));
    assert_eq!(ids(&ws, next.shipped.keys().copied()), ["TASK-3"]);
    let worker = release(&ws, "worker", None).unwrap();
    assert_eq!(worker.previous.as_deref(), Some("worker/v1.0.0"));
    assert_eq!(worker.commits.len(), 1);
    assert_eq!(
        ws.items[*worker.shipped.keys().next().unwrap()].system,
        "app"
    );
    let err = release(&ws, "untagged", None).unwrap_err();
    assert!(err.contains("no `tag` pattern"), "{err}");
    assert_eq!(
        message(&ws, "app", "1.1.0").unwrap(),
        None,
        "a lightweight tag has no message"
    );
}

/// A repository with one system and `tags` on its first commit, then one
/// commit per message.
fn mini(tags: &[&str], messages: &[&str]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    write(
        r,
        "devkit.toml",
        "schema = 1\n[[system]]\nname = \"app\"\npath = \".\"\ntag = \"v{version}\"\n",
    );
    git(r, &["init", "-q"]);
    git(r, &["config", "user.email", "t@example.com"]);
    git(r, &["config", "user.name", "T"]);
    if !tags.is_empty() {
        commit(r, "src/first.rs", "0", "start");
        for t in tags {
            git(r, &["tag", t]);
        }
    }
    for (n, m) in messages.iter().enumerate() {
        commit(r, &format!("src/{n}.rs"), "x", m);
    }
    dir
}

fn suggested(tags: &[&str], messages: &[&str]) -> Option<String> {
    let r = mini(tags, messages);
    let ws = Workspace::open(r.path()).unwrap();
    let v = suggest(&ws, &release(&ws, "app", None).unwrap());
    let direct = devkit_core::releases::suggested(&ws, "app").unwrap();
    assert_eq!(direct, v, "without working out the tickets");
    v
}

// REL-013
#[test]
fn suggested_version() {
    let s = |v: &str| Some(v.to_string());
    assert_eq!(suggested(&[], &["fix: a"]), s("0.1.0"), "no release yet");
    assert_eq!(suggested(&["v1.4.2"], &["fix: a", "docs: b"]), s("1.4.3"));
    assert_eq!(
        suggested(&["v1.4.2"], &["fix: a", "feat(x): b"]),
        s("1.5.0")
    );
    assert_eq!(suggested(&["v1.4.2"], &["feat!: a", "fix: b"]), s("2.0.0"));
    assert_eq!(
        suggested(&["v1.4.2"], &["fix: a\n\nBREAKING CHANGE: gone"]),
        s("2.0.0")
    );
    assert_eq!(suggested(&["v0.3.1"], &["fix(x)!: a"]), s("0.4.0"));
    assert_eq!(suggested(&["v0.3.1"], &["feat: a"]), s("0.4.0"));
    assert_eq!(suggested(&["v1.4.2"], &[]), None, "nothing changed");
    // the highest tag is the latest release
    assert_eq!(suggested(&["v1.9.0", "v1.10.0"], &["fix: a"]), s("1.10.1"));
}

// REL-011, REL-012, REL-014, REL-019
#[test]
fn creating_releases() {
    let r = repo();
    let ws = Workspace::open(r.path()).unwrap();
    let refused = |version: &str, notes: Option<&str>, expect: &str| {
        let err = create(&ws, "app", version, notes).unwrap_err();
        assert!(err.contains(expect), "{version}: {err}");
        assert_eq!(versions(&ws, "app").unwrap().len(), 3, "nothing is created");
    };
    refused("1.2", None, "not a version");
    refused("1.2.x", None, "not a version");
    refused("1.1.0", None, "exists");
    refused("1.0.5", None, "not higher than the latest release `1.1.0`");
    refused("1.2.0", Some("  \n"), "notes are empty");
    let before = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(r.path())
        .output()
        .unwrap()
        .stdout;
    let made = create(&ws, "app", "1.2.0", None).unwrap();
    assert_eq!(made.tag, "v1.2.0");
    assert!(made.warnings.is_empty(), "{:?}", made.warnings);
    let ws = Workspace::open(r.path()).unwrap();
    assert_eq!(versions(&ws, "app").unwrap()[0], "1.2.0");
    let saved = message(&ws, "app", "1.2.0").unwrap().unwrap();
    assert_eq!(
        saved,
        release(&ws, "app", Some("1.2.0"))
            .unwrap()
            .notes(&ws)
            .trim_end(),
        "the saved message is the generated notes, headings kept"
    );
    assert!(saved.starts_with("## feat\n"), "{saved}");
    let after = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(r.path())
        .output()
        .unwrap()
        .stdout;
    assert!(before.is_empty());
    assert_eq!(made.added, ["TASK-3"]);
    assert_eq!(
        String::from_utf8(after).unwrap(),
        " M \"backlog/tasks/task-3 - C.md\"\n",
        "besides the tag only the shipped ticket in no release is written"
    );
    let err = create(&ws, "app", "1.3.0", None).unwrap_err();
    assert!(err.contains("no unreleased changes"), "{err}");

    // a prefixed pattern
    let made = create(&ws, "worker", "1.1.0", None).unwrap();
    assert_eq!(made.tag, "worker/v1.1.0");
    assert_eq!(versions(&ws, "worker").unwrap(), ["1.1.0", "1.0.0"]);

    // hand-made pre-release and stray tags never count as the latest release
    let r = mini(&["v2.0.0-rc.1", "vNext", "vfoo.bar"], &["fix: a"]);
    let ws = Workspace::open(r.path()).unwrap();
    assert_eq!(versions(&ws, "app").unwrap()[0], "2.0.0-rc.1");
    let err = create(&ws, "app", "01.2.3", None).unwrap_err();
    assert!(err.contains("not a version"), "{err}");
    create(&ws, "app", "2.0.0", None).unwrap();
    assert_eq!(versions(&ws, "app").unwrap()[0], "2.0.0");

    // devkit's own index folder is not work left out of the release
    let r = mini(&["v0.1.0"], &["fix: a"]);
    write(r.path(), ".devkit/index.db", "x");
    let ws = Workspace::open(r.path()).unwrap();
    assert!(
        create(&ws, "app", "0.1.1", None)
            .unwrap()
            .warnings
            .is_empty()
    );

    // given notes are kept as written, '#' lines included; files not
    // committed are warned about
    let r = mini(&["v0.1.0"], &["fix: a"]);
    write(r.path(), "src/loose.rs", "x");
    let ws = Workspace::open(r.path()).unwrap();
    let made = create(&ws, "app", "0.1.1", Some("Hand written\n# kept\n")).unwrap();
    assert!(
        made.warnings[0].contains("uncommitted"),
        "{:?}",
        made.warnings
    );
    assert_eq!(
        message(&ws, "app", "0.1.1").unwrap().as_deref(),
        Some("Hand written\n# kept")
    );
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
    assert_eq!(
        devkit_core::releases::composites(&ws, "worker").unwrap(),
        ["2026-q4"]
    );
    assert!(
        devkit_core::releases::composites(&ws, "app")
            .unwrap()
            .is_empty()
    );
}
