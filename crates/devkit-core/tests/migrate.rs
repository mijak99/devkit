//! The migration mechanism, proven with a test migration that renames a
//! ticket's `tags:` frontmatter key to `labels:`.

use devkit_core::Workspace;
use devkit_core::check::{self, Options};
use devkit_core::migrate::{self, Migration};
use devkit_core::workspace::Source;
use std::fs;
use std::path::Path;
use std::process::Command;

fn tags_to_labels(source: Source, text: &str) -> Option<String> {
    if !matches!(source, Source::Backlog(..)) {
        return None;
    }
    let end = text.find("\n---")?;
    let (head, rest) = text.split_at(end);
    let at = head.find("\ntags:")?;
    Some(format!("{}\nlabels:{}{rest}", &head[..at], &head[at + 6..]))
}

static TEST: &[Migration] = &[Migration {
    number: 2,
    name: "ticket-labels",
    rewrite: tags_to_labels,
}];

const OLD: &str =
    "---\nid: TASK-1\ntitle: One\nstatus: To Do\ntags:\n  - feat\n---\n\n## Description\n";

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    String::from_utf8(out.stdout).unwrap()
}

fn repo(schema: u32) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    fs::write(
        d.join("devkit.toml"),
        format!("# keep me\nschema = {schema}\n[[system]]\nname = \"a\"\npath = \".\"\n"),
    )
    .unwrap();
    fs::create_dir_all(d.join("backlog/tasks")).unwrap();
    fs::write(d.join("backlog/tasks/task-1 - One.md"), OLD).unwrap();
    git(d, &["init", "-q"]);
    git(d, &["config", "user.email", "t@example.com"]);
    git(d, &["config", "user.name", "t"]);
    git(d, &["add", "."]);
    git(d, &["commit", "-q", "-m", "init"]);
    dir
}

fn ticket(d: &Path) -> String {
    fs::read_to_string(d.join("backlog/tasks/task-1 - One.md")).unwrap()
}

// MIGR-001, MIGR-003, MIGR-004
#[test]
fn migrate_rewrites_raises_schema_and_commits_once() {
    let r = repo(1);
    let d = r.path();
    let ws = Workspace::open(d).unwrap();
    let dry = migrate::plan(&ws, TEST).unwrap();
    assert_eq!(dry.applied, ["0002-ticket-labels"]);
    assert_eq!(dry.raised, Some((1, 2)));
    let diff = dry.diff();
    assert!(
        diff.contains("--- a/backlog/tasks/task-1 - One.md\n")
            && diff.contains("\n-tags:\n+labels:\n")
            && diff.contains("\n-schema = 1\n+schema = 2\n"),
        "{diff}"
    );
    // A dry run is the plan alone: nothing was written.
    assert_eq!(ticket(d), OLD);

    assert!(migrate::apply(&ws, &dry).unwrap());
    assert_eq!(ticket(d), OLD.replace("tags:", "labels:"));
    let toml = fs::read_to_string(d.join("devkit.toml")).unwrap();
    assert!(toml.starts_with("# keep me\nschema = 2\n"), "{toml}");
    let msg = git(d, &["log", "-1", "--format=%B"]);
    assert_eq!(
        msg.trim(),
        "chore: migrate to schema 2\n\nMigration: 0002-ticket-labels"
    );
    assert!(git(d, &["status", "--porcelain"]).is_empty());

    // Running it again changes nothing.
    let ws = Workspace::open(d).unwrap();
    let again = migrate::plan(&ws, TEST).unwrap();
    assert!(again.changes.is_empty() && again.applied.is_empty());
    assert!(!migrate::apply(&ws, &again).unwrap());
}

// MIGR-005, CHECK-010
#[test]
fn old_shape_in_a_current_repository_is_flagged_and_fixed() {
    let r = repo(2);
    let d = r.path();
    let ws = Workspace::open(d).unwrap();
    let opts = Options {
        migrations: TEST,
        ..Options::default()
    };
    let f: Vec<_> = check::check(&ws, &opts)
        .into_iter()
        .filter(|f| f.rule == "CHECK-010")
        .collect();
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].path, "backlog/tasks/task-1 - One.md");
    assert!(
        f[0].message.contains("0002-ticket-labels"),
        "{}",
        f[0].message
    );

    let plan = migrate::plan(&ws, TEST).unwrap();
    assert_eq!(plan.raised, None);
    assert_eq!(plan.applied, ["0002-ticket-labels"]);
    assert!(migrate::apply(&ws, &plan).unwrap());
    let msg = git(d, &["log", "-1", "--format=%B"]);
    assert!(msg.contains("\nMigration: 0002-ticket-labels"), "{msg}");
    let ws = Workspace::open(d).unwrap();
    assert!(
        !check::check(&ws, &opts)
            .iter()
            .any(|f| f.rule == "CHECK-010")
    );
}

// MIGR-002
#[test]
fn newer_schema_refuses_writes_and_still_reads() {
    let r = repo(migrate::SCHEMA + 1);
    let d = r.path();
    let ws = Workspace::open(d).unwrap();
    assert_eq!(ws.items.len(), 1);
    let e = ws
        .write(Path::new("x.md"), None, "x")
        .unwrap_err()
        .to_string();
    assert!(
        e.contains(&format!("declares schema {}", migrate::SCHEMA + 1)),
        "{e}"
    );
    assert!(!d.join("x.md").exists());
    assert!(migrate::plan(&ws, migrate::MIGRATIONS).is_err());
}
