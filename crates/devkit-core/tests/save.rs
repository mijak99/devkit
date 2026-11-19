//! CLI-010, TUI-010, WEB-018: what the engine's one write operation does.

use devkit_core::tickets::{self, Saved};
use devkit_core::workspace::Change;
use devkit_core::{Error, Workspace};
use std::fs;
use std::path::Path;

fn git(root: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

const TICKET: &str = "---\nid: TASK-1\ntitle: One\nstatus: To Do\nlabels: []\n---\n";

fn repo(config: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    fs::write(
        r.join("devkit.toml"),
        "schema = 1\n[[system]]\nname = \"app\"\npath = \".\"\n",
    )
    .unwrap();
    fs::create_dir_all(r.join("backlog/tasks")).unwrap();
    fs::write(
        r.join("backlog/config.yml"),
        format!("task_prefix: \"task\"\ndefault_status: \"To Do\"\nstatuses: [\"To Do\", \"Done\"]\n{config}"),
    )
    .unwrap();
    fs::write(r.join("backlog/tasks/task-1 - One.md"), TICKET).unwrap();
    git(r, &["init", "-q"]);
    for (k, v) in [
        ("user.email", "t@example.com"),
        ("user.name", "T"),
        ("commit.gpgsign", "false"),
    ] {
        git(r, &["config", k, v]);
    }
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "-m", "init"]);
    dir
}

fn change(text: &str) -> Change {
    Change {
        path: "backlog/tasks/task-1 - One.md".into(),
        expected: Some(TICKET.into()),
        text: Some(text.into()),
    }
}

fn count(r: &Path) -> usize {
    git(r, &["rev-list", "--count", "HEAD"]).parse().unwrap()
}

#[test]
fn save_commits_what_it_wrote_when_auto_commit_is_on() {
    let dir = repo("auto_commit: true\n");
    let r = dir.path();
    fs::write(r.join("other.txt"), "x").unwrap();
    git(r, &["add", "other.txt"]);
    let ws = Workspace::open(r).unwrap();
    let sys = ws.system("app").unwrap();
    let saved = tickets::save(
        &ws,
        sys,
        &[change(&TICKET.replace("To Do", "Done"))],
        "update TASK-1",
        "TASK-1",
    )
    .unwrap();
    assert_eq!(
        saved,
        Saved {
            committed: Some("chore(backlog): update TASK-1".into()),
            warning: None
        }
    );
    assert_eq!(count(r), 2);
    assert_eq!(
        git(r, &["log", "-1", "--format=%B"]),
        "chore(backlog): update TASK-1\n\nTask: TASK-1"
    );
    assert_eq!(
        git(r, &["show", "--name-only", "--format=", "HEAD"]),
        "backlog/tasks/task-1 - One.md"
    );
    assert_eq!(git(r, &["diff", "--cached", "--name-only"]), "other.txt");
}

#[test]
fn save_writes_but_does_not_commit_when_auto_commit_is_off() {
    let dir = repo("");
    let ws = Workspace::open(dir.path()).unwrap();
    let sys = ws.system("app").unwrap();
    let saved = tickets::save(
        &ws,
        sys,
        &[change(&TICKET.replace("To Do", "Done"))],
        "update TASK-1",
        "TASK-1",
    )
    .unwrap();
    assert_eq!(saved, Saved::default());
    assert_eq!(count(dir.path()), 1);
    assert!(
        fs::read_to_string(dir.path().join("backlog/tasks/task-1 - One.md"))
            .unwrap()
            .contains("Done")
    );
}

#[test]
fn save_refuses_a_changed_file_and_commits_nothing() {
    let dir = repo("auto_commit: true\n");
    let r = dir.path();
    let ws = Workspace::open(r).unwrap();
    let sys = ws.system("app").unwrap();
    let elsewhere = TICKET.replace("One", "Edited elsewhere");
    fs::write(r.join("backlog/tasks/task-1 - One.md"), &elsewhere).unwrap();
    let refused = tickets::save(
        &ws,
        sys,
        &[change(&TICKET.replace("To Do", "Done"))],
        "update TASK-1",
        "TASK-1",
    );
    assert!(matches!(refused, Err(Error::Changed(_))), "{refused:?}");
    assert_eq!(
        fs::read_to_string(r.join("backlog/tasks/task-1 - One.md")).unwrap(),
        elsewhere
    );
    assert_eq!(count(r), 1);
}

#[test]
fn a_refused_commit_is_a_warning_and_the_file_stays_written() {
    let dir = repo("auto_commit: true\n");
    let r = dir.path();
    let hook = r.join(".git/hooks/pre-commit");
    fs::write(&hook, "#!/bin/sh\nexit 1\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let ws = Workspace::open(r).unwrap();
    let sys = ws.system("app").unwrap();
    let saved = tickets::save(
        &ws,
        sys,
        &[change(&TICKET.replace("To Do", "Done"))],
        "update TASK-1",
        "TASK-1",
    )
    .unwrap();
    assert!(saved.committed.is_none());
    assert!(
        saved
            .warning
            .as_deref()
            .is_some_and(|w| w.starts_with("written but not committed: ")),
        "{saved:?}"
    );
    assert_eq!(count(r), 1);
    assert!(
        fs::read_to_string(r.join("backlog/tasks/task-1 - One.md"))
            .unwrap()
            .contains("Done")
    );
}
