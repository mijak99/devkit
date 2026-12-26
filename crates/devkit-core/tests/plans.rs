//! Planned releases (REL-015, REL-016, REL-017, REL-019, REL-020) over a temporary git repository.

use devkit_core::Workspace;
use devkit_core::plans::{self, PlanEdit};
use devkit_core::releases;
use devkit_core::tickets::{self, TicketEdit};
use std::fs;
use std::path::Path;
use std::process::Command;

fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

fn git(r: &Path, args: &[&str]) -> String {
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
    String::from_utf8(out.stdout).unwrap()
}

fn commit(r: &Path, file: &str, text: &str, message: &str) {
    write(r, file, text);
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "-m", message]);
}

fn ticket(n: u32, status: &str) -> String {
    format!("---\nid: TASK-{n}\ntitle: Ticket {n}\nstatus: {status}\nlabels: []\n---\n")
}

/// Tag `v1.0.0`; since then commits naming TASK-1 and TASK-3. TASK-1, TASK-3 and
/// TASK-4 are done, TASK-2 is not.
fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    write(
        r,
        "devkit.toml",
        "schema = 1\n[[system]]\nname = \"app\"\npath = \".\"\ntag = \"v{version}\"\n",
    );
    write(
        r,
        "backlog/config.yml",
        "default_status: \"To Do\"\nstatuses: [\"To Do\", \"Done\"]\nlabels: []\nauto_commit: true\n",
    );
    for (n, status) in [(1, "Done"), (2, "To Do"), (3, "Done"), (4, "Done")] {
        write(
            r,
            &format!("backlog/tasks/task-{n} - T.md"),
            &ticket(n, status),
        );
    }
    git(r, &["init", "-q"]);
    git(r, &["config", "user.email", "t@example.com"]);
    git(r, &["config", "user.name", "T"]);
    commit(r, "src/a.rs", "0", "start");
    git(r, &["tag", "v1.0.0"]);
    commit(r, "src/a.rs", "1", "feat: one\n\nTask: TASK-1");
    commit(r, "src/b.rs", "b", "fix: three\n\nTask: TASK-3");
    dir
}

fn open(r: &Path) -> Workspace {
    Workspace::open(r).unwrap()
}

/// Puts ticket `n` in release `version` as `task edit --release` does.
fn assign(r: &Path, n: u32, version: &str) -> Result<(), String> {
    let ws = open(r);
    let sys = ws.system("app").unwrap();
    let path = r.join(format!("backlog/tasks/task-{n} - T.md"));
    let edit = TicketEdit {
        release: Some(version.into()),
        ..TicketEdit::default()
    };
    let out = tickets::edit(&ws, sys, &fs::read_to_string(&path).unwrap(), &edit)?;
    fs::write(path, out).unwrap();
    Ok(())
}

fn plan(r: &Path, version: &str, edit: PlanEdit) -> Result<(), String> {
    let ws = open(r);
    let change = plans::edit(&ws, "app", version, &edit)?;
    plans::save(&ws, "app", &change).map_err(|e| e.to_string())?;
    Ok(())
}

fn ids(ws: &Workspace, v: &[usize]) -> Vec<String> {
    v.iter().map(|i| ws.items[*i].id.clone()).collect()
}

// REL-015, REL-016: a plan is a file; tickets join it only while it is planned.
#[test]
fn planning_a_release() {
    let dir = repo();
    let r = dir.path();
    let draft = |title: &str, notes: &str| PlanEdit {
        title: Some(title.into()),
        notes: Some(notes.into()),
        rename: None,
    };
    plan(r, "1.1.0", draft("Goal", "Draft notes")).unwrap();
    let file = fs::read_to_string(r.join("backlog/releases/1.1.0.md")).unwrap();
    assert!(file.contains("version: 1.1.0\n"), "{file}");
    let ws = open(r);
    let p = plans::plan(&ws, "app", "1.1.0").unwrap().unwrap();
    assert_eq!(
        (
            p.title.as_deref(),
            p.notes.as_str(),
            p.tag.as_str(),
            p.tagged
        ),
        (Some("Goal"), "Draft notes", "v1.1.0", false)
    );

    // Changing a plan keeps what is not given; an empty title removes it.
    plan(
        r,
        "1.1.0",
        PlanEdit {
            notes: Some("More".into()),
            ..PlanEdit::default()
        },
    )
    .unwrap();
    plan(
        r,
        "1.1.0",
        PlanEdit {
            title: Some(String::new()),
            ..PlanEdit::default()
        },
    )
    .unwrap();
    let p = plans::plan(&open(r), "app", "1.1.0").unwrap().unwrap();
    assert_eq!((p.title, p.notes.as_str()), (None, "More"));

    // Refused: a made version, a bad one, a rename onto a tag or another plan.
    let refused = |version: &str, e: PlanEdit| plan(r, version, e).unwrap_err();
    assert!(refused("1.0.0", PlanEdit::default()).contains("made already"));
    assert!(refused("1.1", PlanEdit::default()).contains("not a version"));
    plan(r, "1.2.0", PlanEdit::default()).unwrap();
    let rename = |to: &str| PlanEdit {
        rename: Some(to.into()),
        ..PlanEdit::default()
    };
    assert!(refused("1.1.0", rename("1.0.0")).contains("exists"));
    assert!(refused("1.1.0", rename("1.2.0")).contains("planned already"));
    assert!(refused("1.5.0", rename("1.6.0")).contains("no planned release"));

    // A ticket joins a planned release, not an unknown or a made one.
    assign(r, 1, "1.1.0").unwrap();
    assert!(
        assign(r, 2, "9.9.9")
            .unwrap_err()
            .contains("no planned release")
    );
    assert!(
        assign(r, 2, "1.0.0")
            .unwrap_err()
            .contains("no planned release")
    );
    let ws = open(r);
    assert_eq!(ids(&ws, &plans::tickets(&ws, "app", "1.1.0")), ["TASK-1"]);
    assign(r, 1, "").unwrap();
    assert!(plans::tickets(&open(r), "app", "1.1.0").is_empty());
}

// REL-021
#[test]
fn the_version_offered_for_a_plan() {
    let dir = repo();
    let r = dir.path();
    let next = || plans::next_version(&open(r), "app").unwrap();
    let made = releases::versions(&open(r), "app").unwrap();
    assert_eq!(made, ["1.0.0"]);
    let offered = next();
    assert_eq!(offered, "1.1.0");
    plan(r, &offered, PlanEdit::default()).unwrap();
    assert_eq!(next(), "1.2.0", "a plan has the suggested version");
    plan(r, "1.4.0", PlanEdit::default()).unwrap();
    assert_eq!(next(), "1.5.0", "after the highest plan");
    // The plans are committed as they are saved.
    git(r, &["tag", "v2.0.0"]);
    assert_eq!(next(), "2.1.0", "nothing unreleased, and only lower plans");
    commit(r, "src/z.rs", "z", "fix: z");
    assert_eq!(next(), "2.0.1", "the suggested version");
}

// REL-017: ready, not finished, not planned, no commits, and warnings.
#[test]
fn reviewing_a_plan() {
    let dir = repo();
    let r = dir.path();
    plan(r, "1.1.0", PlanEdit::default()).unwrap();
    plan(r, "0.5.0", PlanEdit::default()).unwrap();
    for n in [1, 2, 4] {
        assign(r, n, "1.1.0").unwrap();
    }
    let ws = open(r);
    let v = plans::review(&ws, "app", "1.1.0").unwrap();
    assert_eq!(ids(&ws, &v.ready), ["TASK-1", "TASK-4"]);
    assert_eq!(ids(&ws, &v.unfinished), ["TASK-2"]);
    assert_eq!(
        ids(&ws, &v.not_planned),
        ["TASK-3"],
        "named by a commit, in no plan"
    );
    assert_eq!(
        ids(&ws, &v.no_commits),
        ["TASK-4"],
        "done, and no commit names it"
    );
    assert!(v.warnings.is_empty(), "{:?}", v.warnings);
    let low = plans::review(&ws, "app", "0.5.0").unwrap();
    assert!(low.warnings[0].contains("not higher than the latest release `1.0.0`"));
    assert!(plans::review(&ws, "app", "7.0.0").is_err());

    // a ticket planned in another release is not a surprise
    assign(r, 3, "0.5.0").unwrap();
    let ws = open(r);
    assert!(
        plans::review(&ws, "app", "1.1.0")
            .unwrap()
            .not_planned
            .is_empty()
    );

    // nothing unreleased: a warning
    plan(r, "2.0.0", PlanEdit::default()).unwrap();
    git(r, &["tag", "v1.0.5"]);
    let none = plans::review(&open(r), "app", "2.0.0").unwrap();
    assert!(
        none.warnings
            .iter()
            .any(|w| w.contains("no unreleased changes")),
        "{:?}",
        none.warnings
    );
}

// REL-015: only a file whose frontmatter names a version is a plan; an edit that changes
// nothing writes nothing; a plan that was never committed can be renamed.
#[test]
fn hand_written_plans() {
    let dir = repo();
    let r = dir.path();
    write(r, "backlog/releases/readme.md", "# Notes\n");
    write(r, "backlog/releases/bad.md", "---\nversion: next\n---\n");
    write(
        r,
        "backlog/releases/next.md",
        "---\nversion: 1.4.0\ntitle: Hand\n---\n\nText\n",
    );
    let ws = open(r);
    let all: Vec<String> = plans::plans(&ws, "app")
        .unwrap()
        .into_iter()
        .map(|p| p.version)
        .collect();
    assert_eq!(all, ["1.4.0"]);
    let same = plans::edit(
        &ws,
        "app",
        "1.4.0",
        &PlanEdit {
            title: Some("Hand".into()),
            ..PlanEdit::default()
        },
    )
    .unwrap();
    assert!(same.changes.is_empty());

    let rename = PlanEdit {
        rename: Some("1.5.0".into()),
        ..PlanEdit::default()
    };
    let change = plans::edit(&ws, "app", "1.4.0", &rename).unwrap();
    let saved = plans::save(&ws, "app", &change).unwrap();
    assert_eq!(
        saved.warning, None,
        "an untracked old file does not stop the commit"
    );
    assert!(r.join("backlog/releases/1.5.0.md").is_file());
    assert!(!r.join("backlog/releases/next.md").exists());
}

// REL-019: a release is made even when the unfinished tickets cannot be committed.
#[test]
fn a_refused_commit_is_a_warning() {
    let dir = repo();
    let r = dir.path();
    plan(r, "1.1.0", PlanEdit::default()).unwrap();
    assign(r, 2, "1.1.0").unwrap();
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "-m", "chore(backlog): plan"]);
    // git runs hooks through sh on Windows too; elsewhere the file must be executable
    let hook = r.join(".git/hooks/pre-commit");
    fs::write(&hook, "#!/bin/sh\nexit 1\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let made = releases::create(&open(r), "app", "1.1.0", Some("Notes")).unwrap();
    assert_eq!(made.cleared, ["TASK-2"]);
    assert!(
        made.warnings.iter().any(|w| w.contains("not committed")),
        "{:?}",
        made.warnings
    );
    assert!(git(r, &["tag", "--list", "v1.1.0"]).contains("v1.1.0"));
}

// REL-015, REL-019: renaming moves the tickets; making the release uses the draft
// notes and clears the release of the unfinished tickets after the tag.
#[test]
fn renaming_and_releasing_a_plan() {
    let dir = repo();
    let r = dir.path();
    plan(
        r,
        "1.1.0",
        PlanEdit {
            notes: Some("Draft notes".into()),
            ..PlanEdit::default()
        },
    )
    .unwrap();
    for n in [1, 2] {
        assign(r, n, "1.1.0").unwrap();
    }
    plan(
        r,
        "1.1.0",
        PlanEdit {
            rename: Some("1.3.0".into()),
            ..PlanEdit::default()
        },
    )
    .unwrap();
    assert!(!r.join("backlog/releases/1.1.0.md").exists());
    assert!(r.join("backlog/releases/1.3.0.md").is_file());
    let ws = open(r);
    assert_eq!(
        ids(&ws, &plans::tickets(&ws, "app", "1.3.0")),
        ["TASK-1", "TASK-2"]
    );
    assert!(plans::tickets(&ws, "app", "1.1.0").is_empty());
    // the rename was committed with its tickets (ADR 0023)
    let log = git(r, &["log", "-1", "--format=%B"]);
    assert!(
        log.contains("rename planned release 1.1.0 to 1.3.0"),
        "{log}"
    );
    assert!(
        log.contains("Task: TASK-1") && log.contains("Task: TASK-2"),
        "{log}"
    );
    let ws = open(r);
    let made = releases::create(&ws, "app", "1.3.0", None).unwrap();
    assert!(made.warnings.is_empty(), "{:?}", made.warnings);
    assert_eq!(made.cleared, ["TASK-2"]);
    assert_eq!(made.added, ["TASK-3"], "shipped, and in no release");
    assert_eq!(
        releases::message(&ws, "app", "1.3.0").unwrap().as_deref(),
        Some("Draft notes")
    );
    let tag_commit = git(r, &["rev-parse", "v1.3.0^{commit}"]);
    let head = git(r, &["rev-parse", "HEAD"]);
    assert_ne!(tag_commit, head, "the ticket edit comes after the tag");
    let log = git(r, &["log", "-1", "--format=%B"]);
    assert!(
        log.contains("chore(backlog): update the tickets of release 1.3.0"),
        "{log}"
    );
    assert!(
        log.contains("Task: TASK-2") && log.contains("Task: TASK-3") && !log.contains("TASK-1"),
        "{log}"
    );
    let read =
        |n: u32| fs::read_to_string(r.join(format!("backlog/tasks/task-{n} - T.md"))).unwrap();
    assert!(
        !read(2).contains("release:"),
        "an unfinished ticket loses its release"
    );
    assert!(read(1).contains("release: 1.3.0"), "a done one keeps it");
    assert!(
        read(3).contains("release: 1.3.0"),
        "an unplanned one gets it"
    );
    assert!(!read(4).contains("release:"), "no commit names TASK-4");

    // The plan is now a record: fixed, and no ticket joins it.
    let p = plans::plan(&open(r), "app", "1.3.0").unwrap().unwrap();
    assert!(p.tagged);
    assert!(
        plan(r, "1.3.0", PlanEdit::default())
            .unwrap_err()
            .contains("is made")
    );
    assert!(assign(r, 2, "1.3.0").unwrap_err().contains("made already"));
}

// REL-019: without a plan too, the shipped tickets in no release get the version;
// unfinished and archived ones and those in another release are left alone.
#[test]
fn a_release_claims_the_unplanned_tickets_it_ships() {
    let dir = repo();
    let r = dir.path();
    plan(r, "2.0.0", PlanEdit::default()).unwrap();
    assign(r, 4, "2.0.0").unwrap();
    write(r, "backlog/archive/tasks/task-5 - T.md", &ticket(5, "Done"));
    write(r, "backlog/completed/task-6 - T.md", &ticket(6, "Done"));
    commit(
        r,
        "src/c.rs",
        "c",
        "fix: more\n\nTask: TASK-2\nTask: TASK-4\nTask: TASK-5\nTask: TASK-6",
    );
    let made = releases::create(&open(r), "app", "1.1.0", None).unwrap();
    assert!(made.warnings.is_empty(), "{:?}", made.warnings);
    assert_eq!(made.added, ["TASK-1", "TASK-3", "TASK-6"]);
    assert!(made.cleared.is_empty());
    let read = |p: &str| fs::read_to_string(r.join("backlog").join(p)).unwrap();
    assert!(read("tasks/task-1 - T.md").contains("release: 1.1.0"));
    assert!(!read("tasks/task-2 - T.md").contains("release:"));
    assert!(read("tasks/task-4 - T.md").contains("release: 2.0.0"));
    assert!(!read("archive/tasks/task-5 - T.md").contains("release:"));
    assert_eq!(git(r, &["status", "--porcelain", "backlog"]), "");
}

// REL-020: a milestone becomes a plan; its tickets without a release join it.
#[test]
fn promoting_a_milestone() {
    let dir = repo();
    let r = dir.path();
    write(
        r,
        "backlog/milestones/m-1 - mvp.md",
        "---\nid: m-1\ntitle: \"MVP\"\n---\n\n## Description\n\nFirst release goals.\n",
    );
    write(
        r,
        "backlog/milestones/m-2 - later.md",
        "---\nid: m-2\ntitle: \"Later\"\n---\n\n## Description\n\nMilestone: Later\n",
    );
    for (n, milestone) in [(1, "m-1"), (2, "MVP"), (3, "m-1")] {
        let text = ticket(n, if n == 2 { "To Do" } else { "Done" }).replace(
            "labels: []\n",
            &format!("labels: []\nmilestone: {milestone}\n"),
        );
        write(r, &format!("backlog/tasks/task-{n} - T.md"), &text);
    }
    // TASK-4 was released in 1.0.0 and keeps that
    write(r, "backlog/releases/1.0.0.md", "---\nversion: 1.0.0\n---\n");
    let text = ticket(4, "Done").replace(
        "labels: []\n",
        "labels: []\nmilestone: m-1\nrelease: 1.0.0\n",
    );
    write(r, "backlog/tasks/task-4 - T.md", &text);
    plan(r, "1.2.0", PlanEdit::default()).unwrap();
    assign(r, 3, "1.2.0").unwrap();

    let ws = open(r);
    let err = plans::promote(&ws, "app", "m-1", "1.3.0").unwrap_err();
    assert!(err.contains("TASK-3 (1.2.0)"), "{err}");
    assert!(
        plans::plan(&ws, "app", "1.3.0").unwrap().is_none(),
        "nothing was written"
    );
    assert!(
        plans::promote(&ws, "app", "m-9", "1.3.0")
            .unwrap_err()
            .contains("no active milestone")
    );

    assign(r, 3, "").unwrap();
    let ws = open(r);
    let change = plans::promote(&ws, "app", "MVP", "1.3.0").unwrap();
    plans::save(&ws, "app", &change).unwrap();
    let ws = open(r);
    let p = plans::plan(&ws, "app", "1.3.0").unwrap().unwrap();
    assert_eq!(
        (p.title.as_deref(), p.notes.as_str()),
        (Some("MVP"), "First release goals.")
    );
    assert_eq!(
        ids(&ws, &plans::tickets(&ws, "app", "1.3.0")),
        ["TASK-1", "TASK-2", "TASK-3"]
    );
    assert_eq!(
        ids(&ws, &plans::tickets(&ws, "app", "1.0.0")),
        ["TASK-4"],
        "a made release is left alone"
    );
    let log = git(r, &["log", "-1", "--format=%B"]);
    assert!(
        log.contains("promote milestone m-1 to release 1.3.0") && log.contains("Task: TASK-3"),
        "{log}"
    );
    assert!(
        plans::promote(&ws, "app", "m-1", "1.3.0")
            .unwrap_err()
            .contains("planned already")
    );

    // only the default description line: no draft notes
    let change = plans::promote(&ws, "app", "m-2", "1.4.0").unwrap();
    plans::save(&ws, "app", &change).unwrap();
    let p = plans::plan(&open(r), "app", "1.4.0").unwrap().unwrap();
    assert_eq!((p.title.as_deref(), p.notes.as_str()), (Some("Later"), ""));
}
