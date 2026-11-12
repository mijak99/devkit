//! The devkit binary against temporary repositories.

use devkit_core::{Checklist, Section, TicketDoc};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const CONFIG: &str = "task_prefix: \"task\"\ndefault_status: \"To Do\"\nstatuses: [\"To Do\", \"In Progress\", \"Review\", \"Done\"]\ndefinition_of_done: [\"tests pass\"]\n";

const TICKET: &str = "---\nid: TASK-1\ntitle: TITLE\nstatus: To Do\nassignee: []\ncreated_date: '2026-01-01 10:00'\nlabels:\n  - feat\ndependencies: []\n---\n\n## Description\n\n<!-- SECTION:DESCRIPTION:BEGIN -->\nDo it.\n<!-- SECTION:DESCRIPTION:END -->\n\n## Acceptance Criteria\n<!-- AC:BEGIN -->\n- [ ] #1 One\n- [ ] #2 Two\n<!-- AC:END -->\n\n## Implementation Notes\n\n<!-- SECTION:NOTES:BEGIN -->\nEarlier note\n  indented, trailing spaces   \n<!-- SECTION:NOTES:END -->\n";

/// A repository with `systems` as (name, path), each holding TASK-1 titled
/// after its system.
fn repo(systems: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let mut toml = String::from("schema = 1\n");
    for (name, path) in systems {
        toml += &format!("[[system]]\nname = \"{name}\"\npath = \"{path}\"\n");
        let backlog = dir.path().join(path).join("backlog");
        fs::create_dir_all(backlog.join("tasks")).unwrap();
        fs::write(backlog.join("config.yml"), CONFIG).unwrap();
        fs::write(
            backlog.join("tasks/task-1 - First.md"),
            TICKET.replace("TITLE", &format!("{name} one")),
        )
        .unwrap();
    }
    fs::write(dir.path().join("devkit.toml"), toml).unwrap();
    dir
}

fn devkit(cwd: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_devkit"))
        .args(args)
        .current_dir(cwd)
        .output()
        .unwrap()
}

/// Runs and asserts success; returns stdout.
fn ok(cwd: &Path, args: &[&str]) -> String {
    let out = devkit(cwd, args);
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn ticket(dir: &Path) -> PathBuf {
    dir.join("backlog/tasks/task-1 - First.md")
}

fn doc(path: &Path) -> TicketDoc {
    TicketDoc::parse(&fs::read_to_string(path).unwrap())
}

// CLI-001: the flow skills' commands, as written in ai-skills/flow/skills.
#[test]
fn flow_commands_run_unchanged() {
    let r = repo(&[("app", ".")]);
    let d = r.path();
    assert!(ok(d, &["task", "1", "--plain"]).contains("Task TASK-1 - app one"));
    assert!(ok(d, &["task", "list", "--plain"]).contains("TASK-1 - app one"));
    ok(d, &["task", "edit", "1", "-l", "feat,security"]);
    ok(
        d,
        &["task", "edit", "1", "--append-notes", "Spec: AUTH-001..003"],
    );
    ok(d, &["task", "edit", "1", "-s", "In Progress"]);
    ok(d, &["task", "edit", "1", "--plan", "1. Build it"]);
    ok(d, &["task", "edit", "1", "--final-summary", "Built it."]);
    ok(
        d,
        &["task", "edit", "1", "--check-ac", "1", "--check-ac", "2"],
    );
    ok(d, &["task", "edit", "1", "-s", "review"]);

    let t = doc(&ticket(d));
    let fm = t.frontmatter().unwrap();
    assert_eq!(fm.get_list("labels").unwrap(), ["feat", "security"]);
    assert_eq!(fm.get_str("status").unwrap().unwrap(), "Review");
    assert!(fm.get_str("updated_date").unwrap().unwrap().ends_with('Z'));
    let b = t.body();
    assert_eq!(b.section(Section::Plan).unwrap(), "1. Build it");
    assert_eq!(b.section(Section::FinalSummary).unwrap(), "Built it.");
    assert!(
        b.section(Section::Notes)
            .unwrap()
            .ends_with("\n\nSpec: AUTH-001..003")
    );
    assert!(
        b.checklist(Checklist::AcceptanceCriteria)
            .iter()
            .all(|i| i.checked)
    );
}

// CLI-001: the remaining fields, on create and edit.
#[test]
fn create_and_edit_fields() {
    let r = repo(&[("app", ".")]);
    let d = r.path();
    fs::create_dir_all(d.join("backlog/completed")).unwrap();
    fs::write(
        d.join("backlog/completed/task-5 - Old.md"),
        "---\nid: TASK-5\ntitle: Old\n---\n",
    )
    .unwrap();
    let out = ok(
        d,
        &[
            "task",
            "create",
            "Second: a/b",
            "-d",
            "Why.",
            "-l",
            "fix",
            "--ac",
            "A, with comma",
            "--dep",
            "1",
            "-m",
            "m-1",
        ],
    );
    assert!(out.contains("Created TASK-6"), "{out}");
    let path = d.join("backlog/tasks/task-6 - Second-a-b.md");
    let t = doc(&path);
    let fm = t.frontmatter().unwrap();
    assert_eq!(fm.get_str("title").unwrap().unwrap(), "Second: a/b");
    assert_eq!(fm.get_str("status").unwrap().unwrap(), "To Do");
    assert_eq!(fm.get_list("dependencies").unwrap(), ["TASK-1"]);
    assert_eq!(fm.get_str("milestone").unwrap().unwrap(), "m-1");
    assert_eq!(t.body().section(Section::Description).unwrap(), "Why.");
    assert_eq!(
        t.body().checklist(Checklist::AcceptanceCriteria)[0].text,
        "A, with comma"
    );
    assert_eq!(
        t.body().checklist(Checklist::DefinitionOfDone)[0].text,
        "tests pass"
    );

    ok(
        d,
        &[
            "task",
            "edit",
            "TASK-6",
            "-t",
            "Renamed",
            "-a",
            "@me,@you",
            "--add-label",
            "x",
            "--remove-label",
            "fix",
            "-m",
            "",
            "--dep",
            "",
            "--notes",
            "Replaced",
        ],
    );
    let t = doc(&path);
    let fm = t.frontmatter().unwrap();
    assert_eq!(fm.get_str("title").unwrap().unwrap(), "Renamed");
    assert_eq!(fm.get_list("assignee").unwrap(), ["@me", "@you"]);
    assert_eq!(fm.get_list("labels").unwrap(), ["x"]);
    assert!(!fm.contains("milestone"));
    assert!(fm.get_list("dependencies").unwrap().is_empty());
    assert_eq!(t.body().section(Section::Notes).unwrap(), "Replaced");
}

// CLI-002
#[test]
fn append_notes_keeps_earlier_notes() {
    let r = repo(&[("app", ".")]);
    let d = r.path();
    ok(d, &["task", "edit", "1", "--append-notes", "first"]);
    ok(
        d,
        &[
            "task",
            "edit",
            "1",
            "--append-notes",
            "second",
            "--append-notes",
            "third",
        ],
    );
    let new = fs::read_to_string(ticket(d)).unwrap();
    assert!(new.contains(
        "<!-- SECTION:NOTES:BEGIN -->\nEarlier note\n  indented, trailing spaces   \n\nfirst\n\nsecond\n\nthird\n<!-- SECTION:NOTES:END -->"
    ));
}

// CLI-003
#[test]
fn json_output_validates_against_schema() {
    let schema_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/schema/v1.json");
    let schema: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(schema_path).unwrap()).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    let r = repo(&[("app", "."), ("worker", "worker")]);
    let d = r.path();
    ok(
        d,
        &[
            "task",
            "edit",
            "1",
            "-m",
            "m-1",
            "--plan",
            "p",
            "--final-summary",
            "f",
        ],
    );
    for args in [
        &["task", "list", "--json"][..],
        &["task", "1", "--json"],
        &["task", "view", "worker:1", "--json"],
    ] {
        let out: serde_json::Value = serde_json::from_str(&ok(d, args)).unwrap();
        let errors: Vec<_> = validator.iter_errors(&out).map(|e| e.to_string()).collect();
        assert!(errors.is_empty(), "{args:?}: {errors:?}");
    }
    let mut bad: serde_json::Value =
        serde_json::from_str(&ok(d, &["task", "1", "--json"])).unwrap();
    bad["task"]["extra"] = 1.into();
    assert!(
        !validator.is_valid(&bad),
        "schema must reject unknown fields"
    );
}

// CLI-004
#[test]
fn failing_edit_changes_nothing() {
    let r = repo(&[("app", ".")]);
    let d = r.path();
    let before = fs::read(ticket(d)).unwrap();
    for args in [
        &["task", "edit", "1", "--check-ac", "9"][..],
        &["task", "edit", "1", "-s", "Bogus"],
        &[
            "task",
            "edit",
            "1",
            "-s",
            "Done",
            "--append-notes",
            "x",
            "--check-ac",
            "9",
        ],
    ] {
        let out = devkit(d, args);
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{args:?}");
        assert!(
            err.contains("TASK-1") && err.contains("task-1 - First.md"),
            "{err}"
        );
        assert_eq!(fs::read(ticket(d)).unwrap(), before, "{args:?}");
    }
    let out = devkit(d, &["task", "edit", "404", "-s", "Done"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("404"));
    let out = devkit(d, &["task", "edit", "1", "--dod", "x"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("backlog"));
    assert_eq!(fs::read(ticket(d)).unwrap(), before);
}

// SYS-005
#[test]
fn scope_follows_flag_then_directory() {
    let r = repo(&[("app", "."), ("worker", "worker")]);
    let d = r.path();
    let root = ok(d, &["task", "list", "--plain"]);
    assert!(
        root.contains("app one") && !root.contains("worker one"),
        "{root}"
    );
    let w = ok(&d.join("worker/backlog"), &["task", "list", "--plain"]);
    assert!(w.contains("worker one") && !w.contains("app one"), "{w}");
    assert!(ok(d, &["--system", "worker", "task", "1"]).contains("worker one"));
    assert!(ok(d, &["task", "1"]).contains("app one"));
    assert!(ok(d, &["task", "worker:1"]).contains("worker one"));
    ok(d, &["task", "edit", "worker:1", "-s", "Done"]);
    assert!(
        fs::read_to_string(ticket(&d.join("worker")))
            .unwrap()
            .contains("status: Done")
    );
    let out = devkit(d, &["--system", "nope", "task", "list"]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("app, worker"));
}

// LINK-003: --dep keeps local blockers in dependencies, others in relations:.
#[test]
fn cross_system_dep_goes_to_relations() {
    let r = repo(&[("app", "."), ("worker", "worker")]);
    let d = r.path();
    ok(d, &["task", "create", "Two"]);
    ok(d, &["task", "edit", "1", "--dep", "2,worker:1"]);
    let fm = doc(&ticket(d)).frontmatter().unwrap().clone();
    assert_eq!(fm.get_list("dependencies").unwrap(), ["TASK-2"]);
    assert_eq!(
        fm.get_list("relations").unwrap(),
        ["blocked by worker:TASK-1"]
    );
    ok(d, &["task", "edit", "1", "--dep", ""]);
    let fm = doc(&ticket(d)).frontmatter().unwrap().clone();
    assert!(fm.get_list("dependencies").unwrap().is_empty());
    assert!(fm.get_list("relations").unwrap().is_empty());
}

// SYS-005: no system holds the working directory.
#[test]
fn reads_span_all_systems_and_writes_need_one() {
    let r = repo(&[("a", "a"), ("b", "b")]);
    let d = r.path();
    let all = ok(d, &["task", "list", "--plain"]);
    assert!(
        all.contains("a:TASK-1 - a one") && all.contains("b:TASK-1 - b one"),
        "{all}"
    );
    let out = devkit(d, &["task", "1"]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("a:TASK-1"));
    for args in [
        &["task", "edit", "1", "-s", "Done"][..],
        &["task", "create", "New"],
    ] {
        let out = devkit(d, args);
        assert!(!out.status.success(), "{args:?}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("systems: a, b"));
    }
    assert!(ok(d, &["--system", "b", "task", "create", "New"]).contains("Created TASK-2"));
}
