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

// CLI-001: the flow skills' commands, as written in skills/.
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
    ok(d, &["task", "edit", "1", "--check-ac", "1,2"]);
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
            "--priority",
            "High",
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
    assert_eq!(fm.get_str("priority").unwrap().unwrap(), "high");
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
            "--priority",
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
    assert!(!fm.contains("priority"));
    assert!(fm.get_list("dependencies").unwrap().is_empty());
    assert_eq!(t.body().section(Section::Notes).unwrap(), "Replaced");
}

// CLI-001: an unknown priority is refused and nothing is written.
#[test]
fn unknown_priority_writes_nothing() {
    let r = repo(&[("app", ".")]);
    let d = r.path();
    ok(d, &["task", "create", "One"]);
    let before = fs::read_to_string(ticket(d)).ok();
    let out = devkit(d, &["task", "edit", "1", "--priority", "urgent"]);
    assert!(!out.status.success());
    assert_eq!(fs::read_to_string(ticket(d)).ok(), before);
    assert!(
        !devkit(d, &["task", "create", "Two", "--priority", "x"])
            .status
            .success()
    );
    assert!(!d.join("backlog/tasks/task-2 - Two.md").exists());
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

// CLI-008, WEB-004: a status change drops the board position, as a move to
// another column in the web UI does; the same status keeps it.
#[test]
fn status_change_drops_the_ordinal() {
    let r = repo(&[("app", ".")]);
    let d = r.path();
    let path = ticket(d);
    let placed = fs::read_to_string(&path)
        .unwrap()
        .replace("dependencies: []\n", "dependencies: []\nordinal: 3000\n");
    fs::write(&path, placed).unwrap();
    ok(d, &["task", "edit", "1", "-s", "to do"]);
    assert!(
        fs::read_to_string(&path)
            .unwrap()
            .contains("ordinal: 3000\n")
    );
    ok(d, &["task", "edit", "1", "-s", "In Progress"]);
    let moved = fs::read_to_string(&path).unwrap();
    assert!(
        moved.contains("status: In Progress\n") && !moved.contains("ordinal"),
        "{moved}"
    );
}

// CLI-003
#[test]
fn json_output_validates_against_schema() {
    let validator = validator();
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

// REL-006: a system without a tag pattern has composite releases too.
#[test]
fn composite_releases_are_listed_without_a_tag_pattern() {
    let r = repo(&[("app", ".")]);
    let d = r.path();
    // A file of that name is not the folder.
    fs::write(d.join("releases"), "x").unwrap();
    let out = devkit(d, &["release", "list", "app"]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("no `tag` pattern"));
    fs::remove_file(d.join("releases")).unwrap();
    fs::create_dir(d.join("releases")).unwrap();
    fs::write(d.join("releases/q4.toml"), "app = \"1.0\"\n").unwrap();
    assert_eq!(
        ok(d, &["release", "list", "app"]),
        "(no releases)\nq4  (composite)\n"
    );
}

// CLI-009
#[test]
fn search_puts_the_named_item_first_and_takes_an_id_without_its_dash() {
    let r = traced_repo();
    let d = r.path();
    ok(
        d,
        &[
            "--system",
            "app",
            "task",
            "edit",
            "1",
            "-t",
            "After AUTH-002",
        ],
    );
    for words in ["AUTH-002", "auth002"] {
        let out = ok(d, &["--system", "app", "search", words]);
        let ids: Vec<_> = out.lines().filter(|l| !l.starts_with(' ')).collect();
        assert_eq!(
            ids,
            [
                "AUTH-002 - Untested (requirement)",
                "TASK-1 - After AUTH-002 (ticket)"
            ],
            "{words}"
        );
    }
}

// CLI-009, CLI-003
#[test]
fn search_lists_matches_and_validates_json() {
    let r = repo(&[("app", "."), ("worker", "worker")]);
    let d = r.path();
    assert_eq!(
        ok(d, &["search", "earlier"]),
        "TASK-1 - app one (ticket)\n    Earlier note\n"
    );
    assert_eq!(ok(d, &["search", "nothing", "matches"]), "");
    assert_eq!(ok(d, &["search", "-s", "In Progress"]), "");
    assert!(ok(d, &["search", "-s", "to do"]).starts_with("TASK-1 - app one (ticket)\n"));
    assert!(ok(d, &["--system", "worker", "search", "one"]).starts_with("TASK-1 - worker one"));
    assert_eq!(
        ok(d, &["search", "one", "--limit", "0"]),
        "showing 0 of 1\n"
    );
    let bad = devkit(d, &["search", "one", "--kind", "commit"]);
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("cannot search kind `commit`"));
    let out: serde_json::Value =
        serde_json::from_str(&ok(d, &["search", "one", "--json"])).unwrap();
    let errors: Vec<_> = validator()
        .iter_errors(&out)
        .map(|e| e.to_string())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(out["total"], 1);
    assert_eq!(out["results"][0]["location"], "active");
}

/// A file Backlog.md 1.55.3 wrote (tests/fixtures/dod/SOURCE.md).
fn dod_golden(name: &str) -> String {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/dod");
    fs::read_to_string(dir.join(format!("{name}.md"))).unwrap()
}

// CLI-015, CLI-011
#[test]
fn dod_flags_write_what_backlog_md_writes() {
    let r = repo(&[("app", ".")]);
    let d = r.path();
    let path = d.join("backlog/tasks/task-5 - Five.md");
    let undated = |s: &str| {
        let keep = |l: &&str| !l.starts_with("updated_date:");
        s.split_inclusive('\n').filter(keep).collect::<String>()
    };
    fs::write(&path, dod_golden("0-start")).unwrap();
    for (flags, golden) in [
        (
            &["--dod", "First", "--dod", "  Second  ", "--dod", "a, b"][..],
            "1-dod",
        ),
        (&["--check-dod", "1", "--check-dod", "3"], "2-check-dod"),
        (&["--uncheck-dod", "1"], "3-uncheck-dod"),
        (&["--remove-dod", "1"], "4-remove-dod"),
        (
            &["--remove-dod", "1", "--check-dod", "2", "--dod", "New"],
            "5-combined",
        ),
        (&["--remove-dod", "1,2"], "6-remove-all"),
        (&["--remove-ac", "1"], "7-remove-all-ac"),
        (&["--dod", "Again", "--dod", " "], "8-again"),
    ] {
        ok(d, &[&["task", "edit", "5"], flags].concat());
        let got = fs::read_to_string(&path).unwrap();
        assert_eq!(undated(&got), undated(&dod_golden(golden)), "{golden}");
    }

    let before = fs::read_to_string(&path).unwrap();
    for flag in ["--check-dod", "--uncheck-dod", "--remove-dod"] {
        let out = devkit(d, &["task", "edit", "5", flag, "1,9"]);
        assert_eq!(out.status.code(), Some(1));
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(
            err.contains("Definition of Done") && err.contains('9'),
            "{err}"
        );
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), before);

    // On create the items follow the configured ones.
    let config = d.join("backlog/config.yml");
    fs::write(&config, CONFIG.replace("tests pass", "Default A")).unwrap();
    ok(
        d,
        &["task", "create", "Six", "-d", "Desc", "--dod", "Extra"],
    );
    let got = fs::read_to_string(d.join("backlog/tasks/task-6 - Six.md")).unwrap();
    let golden = dod_golden("create-defaults");
    let body = |s: &str| s[s.find("\n---\n").unwrap()..].to_string();
    assert_eq!(body(&got), body(&golden));

    // The Definition of Done as the file's last section; a blank criterion adds nothing.
    ok(
        d,
        &["task", "edit", "6", "--remove-dod", "1,2", "--ac", " "],
    );
    let got = fs::read_to_string(d.join("backlog/tasks/task-6 - Six.md")).unwrap();
    assert_eq!(body(&got), body(&dod_golden("remove-last-section")));
}

// CLI-014, CLI-010
#[test]
fn a_ticket_is_ordered_within_its_column() {
    let dir = git_repo("auto_commit: true\n");
    let d = dir.path();
    for title in ["Two", "Three"] {
        ok(d, &["task", "create", title]);
    }
    ok(d, &["task", "create", "Other", "-s", "Done"]);
    let order = || {
        let ws = devkit_core::Workspace::open(d).unwrap();
        let todo = |i: &&devkit_core::Item| {
            let status = i.ticket.as_ref().and_then(|t| t.status.as_deref());
            status == Some("To Do")
        };
        let mut items: Vec<_> = ws.items_of("a").filter(todo).collect();
        items.sort_by_key(|i| devkit_core::tickets::order(i));
        items.iter().map(|i| i.id.clone()).collect::<Vec<_>>()
    };
    assert_eq!(order(), ["TASK-1", "TASK-2", "TASK-3"]);
    assert_eq!(
        ok(d, &["task", "move", "3", "--before", "1"]),
        "Moved TASK-3 before TASK-1\nCommitted: chore(backlog): update TASK-3\n"
    );
    assert_eq!(order(), ["TASK-3", "TASK-1", "TASK-2"]);
    assert_eq!(
        git(d, &["show", "--name-only", "--format=", "HEAD"]).trim(),
        "backlog/tasks/task-3 - Three.md"
    );
    ok(d, &["task", "move", "3", "--after", "TASK-1"]);
    assert_eq!(order(), ["TASK-1", "TASK-3", "TASK-2"]);

    let head = git(d, &["rev-parse", "HEAD"]);
    assert_eq!(
        ok(d, &["task", "move", "3", "--after", "1"]),
        "TASK-3 is already after TASK-1\n"
    );
    ok(d, &["task", "create", "Old"]);
    ok(d, &["task", "archive", "5"]);
    for (args, why) in [
        (
            ["task", "move", "1", "--after", "4"],
            "4 is not in the column",
        ),
        (
            ["task", "move", "1", "--after", "5"],
            "5 is not in the column",
        ),
        (["task", "move", "1", "--after", "1"], "beside itself"),
        (["task", "move", "1", "--after", "9"], "no ticket 9"),
    ] {
        let out = devkit(d, &args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(err.contains(why), "{err}");
    }
    let since = git(
        d,
        &["log", "--format=%s", &format!("{}..HEAD", head.trim())],
    );
    assert_eq!(
        since.lines().count(),
        2,
        "only the create and archive: {since}"
    );
    for args in [
        &["task", "move", "1"][..],
        &["task", "move", "1", "--after", "2", "--before", "3"],
    ] {
        assert_eq!(devkit(d, args).status.code(), Some(2));
    }

    // Another system's ticket with the same ID as one in the column.
    let r = repo(&[("one", "one"), ("two", "two")]);
    let d = r.path();
    for args in [["one", "A"], ["one", "B"], ["two", "C"]] {
        ok(d, &["--system", args[0], "task", "create", args[1]]);
    }
    let out = devkit(d, &["task", "move", "one:2", "--before", "two:1"]);
    assert_eq!(out.status.code(), Some(1));
    ok(d, &["task", "move", "one:2", "--before", "1"]);
}

// CLI-013
#[test]
fn milestones_are_created_listed_and_closed() {
    let dir = git_repo("auto_commit: true\n");
    let d = dir.path();
    assert_eq!(ok(d, &["milestone", "list"]), "");
    assert_eq!(
        ok(d, &["milestone", "create", "MVP"]),
        "Created m-0\nCommitted: chore(backlog): add milestone m-0\n"
    );
    ok(d, &["milestone", "create", "Later"]);
    ok(d, &["task", "edit", "1", "-m", "mvp"]);
    ok(d, &["task", "create", "Two", "-m", "m-0", "-s", "Done"]);
    assert_eq!(
        ok(d, &["milestone", "list"]),
        "m-0 MVP (1/2 done)\nm-1 Later (0/0 done)\n"
    );
    let out: serde_json::Value =
        serde_json::from_str(&ok(d, &["milestone", "list", "--json"])).unwrap();
    let errors: Vec<_> = validator()
        .iter_errors(&out)
        .map(|e| e.to_string())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(out["milestones"][0]["total"], 2);

    for (args, why) in [
        (["milestone", "close", "m-0"], "`m-0` is used by TASK-1"),
        (["milestone", "close", "m-9"], "no milestone m-9"),
        (["milestone", "create", " "], "milestone title is empty"),
    ] {
        let out = devkit(d, &args);
        assert_eq!(out.status.code(), Some(1));
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(err.contains(why), "{err}");
    }
    ok(d, &["task", "edit", "1", "-s", "Done"]);
    assert_eq!(
        ok(d, &["milestone", "close", "M-0"]),
        "Closed m-0\nCommitted: chore(backlog): close milestone m-0\n"
    );
    assert!(d.join("backlog/archive/milestones/m-0 - mvp.md").is_file());
    assert_eq!(ok(d, &["milestone", "list"]), "m-1 Later (0/0 done)\n");
    let out = devkit(d, &["milestone", "close", "m-0"]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("no active milestone `m-0`"));

    // A title equal to another milestone's ID: the ticket counts once, for the first.
    ok(d, &["milestone", "create", "m-1"]);
    ok(d, &["task", "edit", "2", "-m", "m-1"]);
    assert_eq!(
        ok(d, &["milestone", "list"]),
        "m-1 Later (1/1 done)\nm-2 m-1 (0/0 done)\n"
    );

    // Several systems and none chosen: listed together, written to neither.
    let r = repo(&[("one", "one"), ("two", "two")]);
    let d = r.path();
    let out = devkit(d, &["milestone", "create", "X"]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("systems: one, two"));
    ok(d, &["--system", "two", "milestone", "create", "X"]);
    assert_eq!(ok(d, &["milestone", "list"]), "two:m-0 X (0/0 done)\n");
    let out = devkit(d, &["milestone", "close", "m-0"]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("systems: one, two"));
    assert_eq!(ok(d, &["milestone", "close", "two:m-0"]), "Closed m-0\n");
}

// CLI-012
#[test]
fn adr_list_shows_number_title_and_status() {
    let r = repo(&[("app", "."), ("worker", "worker")]);
    let d = r.path();
    assert_eq!(ok(d, &["adr", "list"]), "");
    for (path, text) in [
        ("docs/adr/0002-b.md", "# 0002. B\nStatus: Accepted\n"),
        (
            "docs/adr/0001-a.md",
            "# 0001. A\nStatus: Superseded by 0002\n",
        ),
        ("worker/docs/adr/0001-w.md", "# 0001. W\n"),
    ] {
        fs::create_dir_all(d.join(path).parent().unwrap()).unwrap();
        fs::write(d.join(path), text).unwrap();
    }
    assert_eq!(
        ok(d, &["--system", "app", "adr", "list"]),
        "0001 A [Superseded by 0002]\n0002 B [Accepted]\n"
    );
    assert_eq!(ok(d, &["--system", "worker", "adr", "list"]), "0001 W\n");
    let out: serde_json::Value =
        serde_json::from_str(&ok(d, &["--system", "app", "adr", "list", "--json"])).unwrap();
    let errors: Vec<_> = validator()
        .iter_errors(&out)
        .map(|e| e.to_string())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(out["adrs"][0]["status"], "Superseded by 0002");
    assert_eq!(out["adrs"][1]["path"], "docs/adr/0002-b.md");

    // Outside every system: all of them, one after the other.
    let r = repo(&[("one", "one"), ("two", "two")]);
    let d = r.path();
    for path in [
        "two/docs/adr/0001-c.md",
        "one/docs/adr/0002-b.md",
        "one/docs/adr/0001-a.md",
    ] {
        fs::create_dir_all(d.join(path).parent().unwrap()).unwrap();
        fs::write(d.join(path), "# T\nStatus:\n").unwrap();
    }
    assert_eq!(
        ok(d, &["adr", "list"]),
        "one:0001 T\none:0002 T\ntwo:0001 T\n"
    );
}

// CLI-011
#[test]
fn remove_ac_deletes_and_renumbers() {
    let r = repo(&[("app", ".")]);
    let d = r.path();
    ok(d, &["task", "edit", "1", "--ac", "Three"]);
    // A new criterion is added after the removals, so they never hit it.
    ok(
        d,
        &["task", "edit", "1", "--remove-ac", "1,3", "--ac", "Four"],
    );
    let doc = TicketDoc::parse(&fs::read_to_string(ticket(d)).unwrap());
    let items = doc.body().checklist(Checklist::AcceptanceCriteria);
    assert_eq!(items.len(), 2);
    assert_eq!((items[0].index, items[0].text.as_str()), (1, "Two"));
    assert_eq!((items[1].index, items[1].text.as_str()), (2, "Four"));
    let before = fs::read(ticket(d)).unwrap();
    let out = devkit(d, &["task", "edit", "1", "--remove-ac", "1,3"]);
    assert!(!out.status.success());
    assert_eq!(fs::read(ticket(d)).unwrap(), before);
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
    let out = devkit(d, &["task", "edit", "1", "--clear-ac"]);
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

fn validator() -> jsonschema::Validator {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/schema/v1.json");
    let schema: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    jsonschema::validator_for(&schema).unwrap()
}

/// `repo` plus a spec with a tested and an untested requirement.
fn traced_repo() -> tempfile::TempDir {
    let r = repo(&[("app", "."), ("worker", "worker")]);
    let d = r.path();
    fs::create_dir_all(d.join("docs/specs")).unwrap();
    fs::create_dir_all(d.join("tests")).unwrap();
    fs::write(
        d.join("docs/specs/auth.md"),
        "---\ncode: AUTH\n---\n# Auth\n\n### AUTH-001: Tested | piped\nStatus: approved\n\n### AUTH-002: Untested\nStatus: approved\n",
    )
    .unwrap();
    fs::write(d.join("tests/auth.rs"), "// AUTH-001\n").unwrap();
    ok(d, &["task", "edit", "1", "--dep", "worker:1"]);
    r
}

// TRACE-003: trace and matrix in plain text, markdown and JSON.
#[test]
fn trace_and_matrix_formats() {
    let r = traced_repo();
    let d = r.path();
    let plain = ok(d, &["trace", "AUTH-001"]);
    assert!(
        plain.starts_with("app:AUTH-001 Tested | piped (requirement)\n"),
        "{plain}"
    );
    assert!(
        plain.contains("Incoming:\n  verified by app:tests/auth.rs (test)\n"),
        "{plain}"
    );
    let md = ok(d, &["trace", "1", "--markdown", "--depth", "2"]);
    assert!(
        md.contains("| 1 | in | app:TASK-1 | blocked by | worker:TASK-1 worker one (ticket) |"),
        "{md}"
    );
    let m = ok(d, &["matrix", "requirement", "test"]);
    assert!(
        m.contains(
            "app:AUTH-001 Tested | piped\n  app:tests/auth.rs  via verified by app:tests/auth.rs\n"
        ),
        "{m}"
    );
    assert!(
        m.contains("app:AUTH-002 Untested\n  (none)\n")
            && m.ends_with("1 of 2 requirement items reach no test item.\n"),
        "{m}"
    );
    // LINK-007: an ADR no document links to is a gap.
    fs::create_dir_all(d.join("docs/adr")).unwrap();
    fs::write(d.join("docs/adr/0008-linked.md"), "# 0008. Linked\n").unwrap();
    fs::write(d.join("docs/adr/0009-alone.md"), "# 0009. Alone\n").unwrap();
    fs::create_dir_all(d.join("docs/design")).unwrap();
    fs::write(
        d.join("docs/design/doc.md"),
        "# Doc\n\n[ADR 0008](../adr/0008-linked.md)\n",
    )
    .unwrap();
    let adrs = ok(d, &["matrix", "adr", "design"]);
    assert!(
        adrs.contains("app:0008 Linked\n  app:doc  via cited by app:doc\n"),
        "{adrs}"
    );
    assert!(adrs.contains("app:0009 Alone\n  (none)\n"), "{adrs}");
    let mmd = ok(d, &["matrix", "requirement", "test", "--markdown"]);
    assert!(
        mmd.contains(
            "| app:AUTH-001 Tested \\| piped | app:tests/auth.rs | verified by app:tests/auth.rs |"
        ),
        "{mmd}"
    );
    assert!(mmd.contains("| app:AUTH-002 Untested | — | |"), "{mmd}");
    let v = validator();
    for args in [
        &["trace", "AUTH-001", "--json", "--depth", "3"][..],
        &["trace", "tests/auth.rs", "--json"],
        &["trace", "1", "--json"],
        &["matrix", "requirement", "test", "--json"],
        &["matrix", "ticket", "ticket", "--json", "--future"],
    ] {
        let out: serde_json::Value = serde_json::from_str(&ok(d, args)).unwrap();
        let errors: Vec<_> = v.iter_errors(&out).map(|e| e.to_string()).collect();
        assert!(errors.is_empty(), "{args:?}: {errors:?}");
    }
    let out = devkit(d, &["matrix", "requirement", "bug"]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("kinds: ticket, draft"));
}

// ADR 0006 / TASK-5 AC #1: the index under .devkit/ changes no output.
#[test]
fn deleting_the_index_changes_nothing() {
    let r = traced_repo();
    let d = r.path();
    let commands: [&[&str]; 5] = [
        &["task", "list", "--json"],
        &["task", "1", "--json"],
        &["trace", "AUTH-001", "--json", "--depth", "3"],
        &["matrix", "requirement", "test", "--json"],
        &["matrix", "ticket", "ticket"],
    ];
    let run = || commands.iter().map(|c| ok(d, c)).collect::<Vec<_>>();
    let first = run();
    assert!(d.join(".devkit/index.db").is_file());
    assert_eq!(run(), first, "warm index");
    fs::remove_dir_all(d.join(".devkit")).unwrap();
    assert_eq!(run(), first, "rebuilt index");
}

// CLI-005: run with `cargo test --release -p devkit-cli -- --ignored`.
#[test]
#[ignore = "timing; run in release"]
fn list_5000_tickets_under_50ms_with_warm_index() {
    let r = repo(&[("app", ".")]);
    let d = r.path();
    for i in 2..=5000 {
        fs::write(
            d.join(format!("backlog/tasks/task-{i} - Generated.md")),
            TICKET
                .replace("TASK-1", &format!("TASK-{i}"))
                .replace("TITLE", "Generated"),
        )
        .unwrap();
    }
    assert_eq!(ok(d, &["task", "list", "--plain"]).lines().count(), 5001);
    let best = (0..5)
        .map(|_| {
            let t = std::time::Instant::now();
            ok(d, &["task", "list", "--plain"]);
            t.elapsed()
        })
        .min()
        .unwrap();
    println!("task list over 5,000 tickets, warm index: {best:?}");
    assert!(best < std::time::Duration::from_millis(50), "{best:?}");
}

// CHECK-001: findings with rule, severity, file and line; exit 1 only on errors.
#[test]
fn check_reports_and_exits_on_errors() {
    let r = traced_repo();
    let d = r.path();
    let out = devkit(d, &["check"]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "warnings only: {text}");
    assert!(
        text.contains("docs/specs/auth.md:9: warning CHECK-007: AUTH-002 has no test naming it"),
        "{text}"
    );
    assert!(text.ends_with("0 errors, 2 warnings\n"), "{text}");
    ok(d, &["task", "edit", "1", "-s", "Done"]);
    let out = devkit(d, &["check"]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(text.contains("backlog/tasks/task-1 - First.md:1: error CHECK-009: TASK-1 is in Done without a final summary"), "{text}");
    assert!(
        out.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json: serde_json::Value =
        serde_json::from_slice(&devkit(d, &["check", "--json"]).stdout).unwrap();
    let errors: Vec<_> = validator()
        .iter_errors(&json)
        .map(|e| e.to_string())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(json["errors"], 2);
}

// IDS-001, IDS-003: next and renumber through the binary, with a shared ID.
#[test]
fn next_and_renumber() {
    let r = repo(&[("app", ".")]);
    let d = r.path();
    assert_eq!(ok(d, &["next", "task"]), "TASK-2\n");
    fs::write(
        d.join("backlog/tasks/task-1 - Copy.md"),
        TICKET.replace("TITLE", "copy"),
    )
    .unwrap();
    ok(d, &["task", "create", "Uses copy", "--dep", "1"]);
    let out = devkit(d, &["renumber", "TASK-1"]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("give system:ID or the file path"));
    let text = ok(
        d,
        &[
            "renumber",
            "backlog/tasks/task-1 - Copy.md",
            "--rewrite",
            "backlog/tasks/task-2 - Uses-copy.md",
        ],
    );
    assert_eq!(
        text,
        "Renumbered TASK-1 to TASK-3\n  moved backlog/tasks/task-1 - Copy.md to backlog/tasks/task-3 - Copy.md\n  updated backlog/tasks/task-2 - Uses-copy.md\n"
    );
    assert!(ok(d, &["task", "2"]).contains("Dependencies: TASK-3"));
    assert!(ok(d, &["task", "1"]).contains("app one"));
}

// GIT-002, GIT-003: the installed commit-msg hook accepts and refuses commits.
#[test]
fn commit_msg_hook() {
    let r = repo(&[("app", "."), ("worker", "worker")]);
    let d = r.path();
    let git = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .current_dir(d)
            .output()
            .unwrap()
    };
    for args in [
        &["init", "-q"][..],
        &["config", "user.email", "t@example.com"],
        &["config", "user.name", "T"],
        &["add", "-A"],
        &["commit", "-q", "-m", "start"],
    ] {
        assert!(git(args).status.success(), "{args:?}");
    }
    assert!(ok(d, &["hook", "install"]).starts_with("Installed "));
    let hook = fs::read_to_string(d.join(".git/hooks/commit-msg")).unwrap();
    assert!(
        hook.starts_with("#!/bin/sh\n# devkit commit-msg hook"),
        "{hook}"
    );

    let try_commit = |files: &[&str], message: &str| {
        for f in files {
            fs::create_dir_all(d.join(f).parent().unwrap()).unwrap();
            fs::write(d.join(f), message).unwrap();
        }
        assert!(git(&["add", "-A"]).status.success());
        git(&["commit", "-q", "-m", message])
    };
    let out = try_commit(&["src/a.rs"], "feat: a\n\nTask: TASK-99");
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("`Task: TASK-99` names no item"));
    assert!(
        try_commit(&["src/a.rs"], "feat: a\n\nTask: TASK-1")
            .status
            .success()
    );
    let out = try_commit(
        &["src/b.rs", "worker/src/b.rs"],
        "feat: both\n\nTask: TASK-1",
    );
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("must be written system:ID"));
    assert!(
        try_commit(
            &["src/b.rs", "worker/src/b.rs"],
            "feat: both\n\nTask: worker:TASK-1"
        )
        .status
        .success()
    );

    // Staged paths are read raw, so a non-ASCII name stays in its system.
    let out = try_commit(&["src/c.rs", "worker/Sök.md"], "feat: c\n\nTask: TASK-1");
    assert!(!out.status.success());

    fs::write(d.join(".git/hooks/commit-msg"), "#!/bin/sh\necho mine\n").unwrap();
    let out = devkit(d, &["hook", "install"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("was not written by devkit"));
}

// REL-004, REL-006, REL-008..REL-014 through the binary; JSON against the schema.
#[test]
fn release_commands() {
    let r = repo(&[("app", ".")]);
    let d = r.path();
    let toml = fs::read_to_string(d.join("devkit.toml")).unwrap();
    fs::write(
        d.join("devkit.toml"),
        toml.replace("path = \".\"\n", "path = \".\"\ntag = \"v{version}\"\n"),
    )
    .unwrap();
    ok(d, &["task", "edit", "1", "-l", "fix", "-s", "Done"]);
    ok(d, &["task", "create", "Half done", "-l", "feat"]);
    let git = |args: &[&str]| {
        assert!(
            Command::new("git")
                .args(args)
                .current_dir(d)
                .output()
                .unwrap()
                .status
                .success(),
            "{args:?}"
        )
    };
    git(&["init", "-q"]);
    git(&["config", "user.email", "t@example.com"]);
    git(&["config", "user.name", "T"]);
    git(&["add", "-A"]);
    git(&[
        "commit",
        "-q",
        "-m",
        "fix: first\n\nTask: TASK-1\nTask: TASK-2",
    ]);
    assert_eq!(ok(d, &["release", "list", "app"]), "(no releases)\n");
    let notes = ok(d, &["release", "notes", "app"]);
    assert!(
        notes.starts_with(
            "# app unreleased\n\nFrom the first commit to HEAD, 1 commits.\nSuggested version: 0.1.0\n"
        ),
        "{notes}"
    );
    assert!(notes.contains("\n## fix\n\n- TASK-1 app one\n"), "{notes}");
    assert!(
        notes.contains("\n## Partly included\n\n- TASK-2 Half done\n"),
        "{notes}"
    );
    let v = validator();
    let valid = |args: &[&str]| {
        let out: serde_json::Value = serde_json::from_str(&ok(d, args)).unwrap();
        let errors: Vec<_> = v.iter_errors(&out).map(|e| e.to_string()).collect();
        assert!(errors.is_empty(), "{args:?}: {errors:?}");
        out
    };
    let j = valid(&["release", "notes", "app", "--json"]);
    assert_eq!(j["release"]["suggested_version"], "0.1.0");
    assert!(j["release"]["version"].is_null() && j["release"]["message"].is_null());

    // REL-011, REL-012: a refused release names why and creates nothing.
    let out = devkit(d, &["release", "create", "app", "0.1"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("not a version"));
    let made = ok(d, &["release", "create", "app", "0.1.0"]);
    assert!(made.starts_with("Created tag v0.1.0 on "), "{made}");
    assert!(
        made.contains("Push it with: git push <remote> v0.1.0"),
        "{made}"
    );
    assert_eq!(ok(d, &["release", "list", "app"]), "0.1.0  v0.1.0\n");
    let saved = ok(d, &["release", "notes", "app", "0.1.0"]);
    assert!(
        saved.starts_with("# app 0.1.0\n\nFrom the first commit to v0.1.0, 1 commits.\n\n## fix\n"),
        "{saved}"
    );

    // REL-014: a saved message wins over the generated notes, which stay available.
    fs::write(d.join("a.rs"), "a").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "feat: next"]);
    let made = ok(
        d,
        &[
            "release",
            "create",
            "app",
            "0.2.0",
            "--notes",
            "Hand written",
        ],
    );
    assert!(made.starts_with("Created tag v0.2.0"), "{made}");
    let saved = ok(d, &["release", "notes", "app", "0.2.0"]);
    assert!(saved.ends_with("\nHand written\n"), "{saved}");
    let generated = ok(d, &["release", "notes", "app", "0.2.0", "--generated"]);
    assert!(generated.contains(" feat: next\n"), "{generated}");
    let j = valid(&["release", "notes", "app", "0.2.0", "--json"]);
    assert_eq!(j["release"]["message"], "Hand written");
    assert!(
        j["release"]["generated"]
            .as_str()
            .unwrap()
            .contains("feat: next")
    );

    // notes from a file and from standard input; not both
    fs::write(d.join("c.rs"), "c").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "fix: file"]);
    let outside = tempfile::tempdir().unwrap();
    let file = outside.path().join("notes.md");
    fs::write(&file, "From a file\n").unwrap();
    let file = file.to_str().unwrap();
    ok(
        d,
        &["release", "create", "app", "0.2.2", "--notes-file", file],
    );
    assert!(ok(d, &["release", "notes", "app", "0.2.2"]).ends_with("\nFrom a file\n"));
    fs::write(d.join("e.rs"), "e").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "fix: stdin"]);
    let mut child = Command::new(env!("CARGO_BIN_EXE_devkit"))
        .args(["release", "create", "app", "0.2.3", "--notes-file", "-"])
        .current_dir(d)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    std::io::Write::write_all(&mut child.stdin.take().unwrap(), b"From stdin\n").unwrap();
    assert!(child.wait().unwrap().success());
    assert!(ok(d, &["release", "notes", "app", "0.2.3"]).ends_with("\nFrom stdin\n"));
    let out = devkit(
        d,
        &[
            "release",
            "create",
            "app",
            "0.2.4",
            "--notes",
            "a",
            "--notes-file",
            file,
        ],
    );
    assert_eq!(
        out.status.code(),
        Some(2),
        "the two ways to give notes conflict"
    );

    fs::create_dir_all(d.join("releases")).unwrap();
    fs::write(
        d.join("releases/platform.toml"),
        "app = \"1.0.0\"\nother = \"2.0\"\n",
    )
    .unwrap();
    assert_eq!(
        ok(d, &["release", "show", "app", "platform"]),
        "# platform (releases/platform.toml)\n\napp 1.0.0  tag v1.0.0\nother 2.0\n"
    );
    let j = valid(&["release", "list", "app", "--json"]);
    assert_eq!(j["composites"], serde_json::json!(["platform"]));
    assert!(ok(d, &["release", "list", "app"]).ends_with("\nplatform  (composite)\n"));
    valid(&["release", "show", "app", "platform", "--json"]);
    fs::write(d.join("b.rs"), "b").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "fix: more"]);
    let j = valid(&["release", "create", "app", "0.3.0", "--json"]);
    assert_eq!(j["release"]["tag"], "v0.3.0");
}

/// A JSON request to a devkit web server; returns the status and body.
fn web(port: u16, method: &str, path: &str, body: &serde_json::Value) -> (u16, String) {
    use std::io::{Read, Write};
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    let body = body.to_string();
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    s.write_all(req.as_bytes()).unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    (
        out[9..12].parse().unwrap(),
        out.split_once("\r\n\r\n")
            .map(|(_, b)| b.to_string())
            .unwrap_or_default(),
    )
}

/// A file without its date lines, which differ by when each edit ran.
fn undated(path: &Path) -> String {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with("updated_date:") && !l.starts_with("created_date:"))
        .collect::<Vec<_>>()
        .join("\n")
}

// WEB-004: a web edit and the equivalent CLI edit write the same file.
#[test]
fn web_and_cli_write_the_same_files() {
    let (a, b) = (repo(&[("app", ".")]), repo(&[("app", ".")]));
    let server = devkit_web::bind(a.path(), 0, None).unwrap();
    let port = server.port();
    std::thread::spawn(move || server.run());

    let get = web(
        port,
        "GET",
        "/api/tickets/app/TASK-1",
        &serde_json::Value::Null,
    );
    let version: serde_json::Value = serde_json::from_str(&get.1).unwrap();
    let edit = serde_json::json!({
        "title": "Renamed", "status": "In Progress", "labels": ["feat", "web"], "assignee": ["@me"],
        "milestone": "m-1", "dependencies": ["2"], "description": "Why.", "plan": "How.",
        "append_notes": ["Later."], "final_summary": "Done.", "add_ac": ["Three"], "check_ac": [2]
    });
    let (s, body) = web(
        port,
        "PUT",
        "/api/tickets/app/TASK-1",
        &serde_json::json!({"version": version["version"], "edit": edit}),
    );
    assert_eq!(s, 200, "{body}");
    ok(
        b.path(),
        &[
            "task",
            "edit",
            "1",
            "-t",
            "Renamed",
            "-s",
            "In Progress",
            "-l",
            "feat,web",
            "-a",
            "@me",
            "-m",
            "m-1",
            "--dep",
            "2",
            "-d",
            "Why.",
            "--plan",
            "How.",
            "--append-notes",
            "Later.",
            "--final-summary",
            "Done.",
            "--ac",
            "Three",
            "--check-ac",
            "2",
        ],
    );
    assert_eq!(undated(&ticket(a.path())), undated(&ticket(b.path())));

    let (s, body) = web(
        port,
        "POST",
        "/api/tickets/app",
        &serde_json::json!({"title": "From both", "labels": ["fix"], "add_ac": ["One"]}),
    );
    assert_eq!(s, 201, "{body}");
    ok(
        b.path(),
        &["task", "create", "From both", "-l", "fix", "--ac", "One"],
    );
    let created = "backlog/tasks/task-2 - From-both.md";
    assert_eq!(
        undated(&a.path().join(created)),
        undated(&b.path().join(created))
    );
}

// CLI-007: archive and unarchive move the file and keep its content.
#[test]
fn archive_and_unarchive() {
    let r = repo(&[("app", ".")]);
    let d = r.path();
    let before = fs::read(ticket(d)).unwrap();
    assert_eq!(
        ok(d, &["task", "archive", "1"]),
        "Archived TASK-1 (backlog/archive/tasks/task-1 - First.md)\n"
    );
    assert!(!ticket(d).exists());
    assert_eq!(
        fs::read(d.join("backlog/archive/tasks/task-1 - First.md")).unwrap(),
        before
    );
    assert!(!ok(d, &["task", "list", "--plain"]).contains("TASK-1"));
    let out = devkit(d, &["task", "archive", "1"]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("TASK-1 is already archived"));
    ok(d, &["task", "unarchive", "TASK-1"]);
    assert_eq!(fs::read(ticket(d)).unwrap(), before);
    assert!(!d.join("backlog/archive/tasks/task-1 - First.md").exists());
}

// MIGR-002, MIGR-004
#[test]
fn newer_schema_reads_but_refuses_writes() {
    let r = repo(&[("a", ".")]);
    let d = r.path();
    assert!(ok(d, &["migrate", "--dry-run"]).starts_with("Nothing to migrate"));
    let toml = fs::read_to_string(d.join("devkit.toml")).unwrap();
    fs::write(
        d.join("devkit.toml"),
        toml.replace("schema = 1", "schema = 99"),
    )
    .unwrap();
    assert!(ok(d, &["task", "list", "--plain"]).contains("a one"));
    let out = devkit(d, &["task", "create", "New"]);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("declares schema 99"), "{err}");
    assert!(!devkit(d, &["migrate"]).status.success());
}

// AGENT-001, AGENT-002, AGENT-007, AGENT-008
#[test]
fn skills_install_in_the_home_folder_or_the_repository() {
    let home = tempfile::tempdir().unwrap();
    let install = |cwd: &Path, args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_devkit"))
            .args(["skills", "install"])
            .args(args)
            .current_dir(cwd)
            .env("HOME", home.path())
            .env("USERPROFILE", home.path())
            .output()
            .unwrap()
    };
    let skill = |root: &Path, folder: &str| root.join(folder).join("skills/flow-spec/SKILL.md");

    // Outside a repository, into the home folder.
    let empty = tempfile::tempdir().unwrap();
    assert!(install(empty.path(), &[]).status.success());
    for folder in [".claude", ".agents"] {
        for name in [
            "devkit",
            "flow-triage",
            "flow-spec",
            "flow-design",
            "flow-adr",
            "flow-deliver",
            "flow-review",
        ] {
            let file = format!("skills/{name}/SKILL.md");
            let source = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(&file);
            assert_eq!(
                fs::read(home.path().join(folder).join(&file)).unwrap(),
                fs::read(source).unwrap(),
                "{folder}/{name}"
            );
        }
    }
    assert!(!install(empty.path(), &["--project"]).status.success());

    let edited = skill(home.path(), ".claude");
    fs::write(&edited, "mine").unwrap();
    let out = install(empty.path(), &[]);
    assert!(!out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(text.matches(": skipped").count(), 1, "{text}");
    assert_eq!(text.matches(": unchanged").count(), 13, "{text}");
    assert_eq!(fs::read_to_string(&edited).unwrap(), "mine");
    assert!(install(empty.path(), &["--force"]).status.success());
    assert_ne!(fs::read_to_string(&edited).unwrap(), "mine");

    // One skill that cannot be written does not stop the others.
    let broken = tempfile::tempdir().unwrap();
    fs::write(broken.path().join("devkit.toml"), "schema = 1\n").unwrap();
    fs::create_dir_all(skill(broken.path(), ".claude")).unwrap();
    let out = install(broken.path(), &["--project"]);
    assert!(!out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(text.matches(": failed").count(), 1, "{text}");
    assert_eq!(text.matches(": created").count(), 13, "{text}");

    // From a subfolder, into the repository root.
    let dir = repo(&[("a", ".")]);
    assert!(
        install(&dir.path().join("backlog"), &["--project"])
            .status
            .success()
    );
    assert!(skill(dir.path(), ".agents").is_file());
}

// AGENT-005
#[test]
fn init_writes_a_config_devkit_opens_and_keeps_an_existing_one() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path().join("my project");
    fs::create_dir_all(d.join("backlog/tasks")).unwrap();
    ok(&d, &["init"]);
    let toml = fs::read_to_string(d.join("devkit.toml")).unwrap();
    assert!(
        toml.contains(
            "name = \"my-project\"
path = \".\"
tag = \"v{version}\""
        ),
        "{toml}"
    );
    ok(&d, &["task", "list"]);
    fs::write(
        d.join("devkit.toml"),
        "schema = 1
",
    )
    .unwrap();
    ok(&d, &["init"]);
    assert_eq!(
        fs::read_to_string(d.join("devkit.toml")).unwrap(),
        "schema = 1
"
    );
}

// AGENT-009
#[test]
fn init_gives_a_new_repository_a_review_status() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    ok(d, &["init"]);
    ok(d, &["task", "create", "First"]);
    ok(d, &["task", "edit", "1", "-s", "Review"]);

    // Nothing is added to a repository that has a devkit.toml.
    fs::remove_file(d.join("backlog/config.yml")).unwrap();
    ok(d, &["init"]);
    assert!(!d.join("backlog/config.yml").exists());

    // An existing Backlog.md config is kept.
    fs::remove_file(d.join("devkit.toml")).unwrap();
    fs::write(d.join("backlog/config.yml"), CONFIG).unwrap();
    assert!(ok(d, &["init"]).contains("backlog/config.yml: unchanged\n"));
    assert_eq!(
        fs::read_to_string(d.join("backlog/config.yml")).unwrap(),
        CONFIG
    );
}

// AGENT-006
#[test]
fn init_adds_the_index_folder_to_an_existing_gitignore_only() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    ok(d, &["init"]);
    assert!(!d.join(".gitignore").exists());
    fs::write(d.join(".gitignore"), "/target\n").unwrap();
    assert!(ok(d, &["init"]).contains(".gitignore: updated\n"));
    assert!(ok(d, &["init"]).contains(".gitignore: unchanged\n"));
    let text = fs::read_to_string(d.join(".gitignore")).unwrap();
    assert_eq!(text, "/target\n.devkit/\n");
}

// AGENT-003, AGENT-004
#[test]
fn init_twice_keeps_rules_and_one_block() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let rules = "# Rules\n\nAlways run the tests.\n";
    fs::write(d.join("CLAUDE.md"), rules).unwrap();
    assert_eq!(
        ok(d, &["init"]),
        "devkit.toml: created\nbacklog/config.yml: created\nAGENTS.md: created\nCLAUDE.md: updated\n"
    );
    assert_eq!(
        ok(d, &["init"]),
        "devkit.toml: unchanged\nAGENTS.md: unchanged\nCLAUDE.md: unchanged\n"
    );
    for name in ["AGENTS.md", "CLAUDE.md"] {
        let text = fs::read_to_string(d.join(name)).unwrap();
        assert_eq!(text.matches("<!-- devkit:begin -->").count(), 1, "{name}");
        assert!(
            text.contains("`devkit instructions <topic>` only"),
            "{name}"
        );
        assert!(
            text.contains("Without those skills, run `devkit instructions`"),
            "{name}"
        );
    }
    assert!(
        fs::read_to_string(d.join("CLAUDE.md"))
            .unwrap()
            .starts_with(rules)
    );
    let guide = ok(d, &["instructions"]);
    assert!(guide.starts_with("# devkit\n") && guide.contains("\n## Commits\n"));
    assert!(ok(d, &["instructions", "references"]).starts_with("## References\n"));
}

fn git(d: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(d)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8(out.stdout).unwrap()
}

/// A git repository holding `repo(&[("a", ".")])` with `config_extra` added
/// to its config.yml, committed once.
fn git_repo(config_extra: &str) -> tempfile::TempDir {
    let dir = repo(&[("a", ".")]);
    let d = dir.path();
    fs::write(
        d.join("backlog/config.yml"),
        format!("{CONFIG}{config_extra}"),
    )
    .unwrap();
    git(d, &["init", "-q"]);
    git(d, &["config", "user.email", "t@example.com"]);
    git(d, &["config", "user.name", "T"]);
    git(d, &["add", "-A"]);
    git(d, &["commit", "-q", "-m", "init"]);
    dir
}

// CLI-010
#[test]
fn auto_commit_commits_only_the_ticket() {
    let dir = git_repo("auto_commit: true\n");
    let d = dir.path();
    fs::write(d.join("other.txt"), "x").unwrap();
    git(d, &["add", "other.txt"]);
    ok(d, &["task", "edit", "1", "-s", "Done"]);
    assert_eq!(
        git(d, &["show", "--name-only", "--format=%B", "HEAD"]).trim(),
        "chore(backlog): update TASK-1\n\nTask: TASK-1\n\n\nbacklog/tasks/task-1 - First.md"
    );
    assert_eq!(
        git(d, &["diff", "--cached", "--name-only"]).trim(),
        "other.txt"
    );
    ok(d, &["task", "create", "New"]);
    assert!(git(d, &["log", "-1", "--format=%s"]).contains("create TASK-2"));
    ok(d, &["task", "archive", "2"]);
    assert!(git(d, &["log", "-1", "--format=%s"]).contains("archive TASK-2"));
    assert!(
        git(d, &["status", "--short", "--untracked-files=no"])
            .lines()
            .all(|l| l.contains("other.txt"))
    );
}

// CLI-010
#[test]
fn auto_commit_is_off_by_default_and_can_bypass_hooks() {
    let dir = git_repo("");
    let d = dir.path();
    ok(d, &["task", "edit", "1", "-s", "Done"]);
    assert_eq!(git(d, &["log", "--oneline"]).lines().count(), 1);

    let dir = git_repo("auto_commit: true\nbypass_git_hooks: true\n");
    let d = dir.path();
    let hook = d.join(".git/hooks/pre-commit");
    fs::write(&hook, "#!/bin/sh\nexit 1\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    }
    ok(d, &["task", "edit", "1", "-s", "Done"]);
    assert_eq!(git(d, &["log", "--oneline"]).lines().count(), 2);
}

// IDS-005: renumber commits the files it wrote, as ticket changes are committed.
#[test]
fn renumber_commits_only_its_files() {
    let dir = git_repo("auto_commit: true\n");
    let d = dir.path();
    ok(d, &["task", "create", "Uses it", "--dep", "1"]);
    fs::write(d.join("other.txt"), "x").unwrap();
    git(d, &["add", "other.txt"]);
    let text = ok(d, &["renumber", "TASK-1"]);
    let subject = "chore(backlog): renumber TASK-1 to TASK-3";
    assert!(text.ends_with(&format!("Committed: {subject}\n")), "{text}");
    assert_eq!(
        git(
            d,
            &["show", "--no-renames", "--name-only", "--format=%B", "HEAD"]
        )
        .trim(),
        format!(
            "{subject}\n\nTask: TASK-3\n\n\nbacklog/tasks/task-1 - First.md\n\
             backlog/tasks/task-2 - Uses-it.md\nbacklog/tasks/task-3 - First.md"
        )
    );
    assert_eq!(
        git(d, &["diff", "--cached", "--name-only"]).trim(),
        "other.txt"
    );

    fs::create_dir_all(d.join("docs/adr")).unwrap();
    fs::write(
        d.join("docs/adr/0001-x.md"),
        "# 0001. X\nStatus: Accepted\n",
    )
    .unwrap();
    ok(d, &["renumber", "0001"]);
    assert_eq!(
        git(d, &["log", "-1", "--format=%B"]).trim(),
        "chore(backlog): renumber 0001 to 0002",
        "only a ticket gets a Task: trailer"
    );

    let dir = git_repo("");
    let d = dir.path();
    ok(d, &["renumber", "TASK-1"]);
    assert_eq!(git(d, &["log", "--oneline"]).lines().count(), 1);
}

// IDS-005, GIT-002: the item's system decides, and a commit over several systems names
// the ticket as `system:ID`.
#[test]
fn renumber_across_systems() {
    for (app, worker, commits) in [("true", "false", 2), ("false", "true", 1)] {
        let dir = repo(&[("app", "."), ("worker", "worker")]);
        let d = dir.path();
        for (path, on) in [("backlog", app), ("worker/backlog", worker)] {
            let config = format!("{CONFIG}auto_commit: {on}\n");
            fs::write(d.join(path).join("config.yml"), config).unwrap();
        }
        let uses = d.join("worker/backlog/tasks/task-1 - First.md");
        let text = fs::read_to_string(&uses).unwrap();
        fs::write(
            &uses,
            text.replace("dependencies: []", "dependencies: ['app:TASK-1']"),
        )
        .unwrap();
        git(d, &["init", "-q"]);
        git(d, &["config", "user.email", "t@example.com"]);
        git(d, &["config", "user.name", "T"]);
        git(d, &["add", "-A"]);
        git(d, &["commit", "-q", "-m", "init"]);
        ok(d, &["renumber", "app:TASK-1"]);
        assert!(fs::read_to_string(&uses).unwrap().contains("app:TASK-2"));
        assert_eq!(git(d, &["log", "--oneline"]).lines().count(), commits);
        if commits == 2 {
            assert!(git(d, &["log", "-1", "--format=%B"]).contains("\nTask: app:TASK-2\n"));
            ok(d, &["check", "--since", "HEAD~1"]);
        }
    }
}

// IDS-005: a refused commit is a warning and the files stay; `bypass_git_hooks` skips the hook.
#[test]
fn renumber_when_a_hook_refuses() {
    for (config, commits) in [
        ("auto_commit: true\n", 1),
        ("auto_commit: true\nbypass_git_hooks: true\n", 2),
    ] {
        let dir = git_repo(config);
        let d = dir.path();
        let hook = d.join(".git/hooks/pre-commit");
        fs::write(&hook, "#!/bin/sh\nexit 1\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let out = devkit(d, &["renumber", "TASK-1"]);
        assert!(out.status.success());
        let warned = String::from_utf8_lossy(&out.stderr).contains("written but not committed");
        assert_eq!(warned, commits == 1);
        assert!(d.join("backlog/tasks/task-2 - First.md").is_file());
        assert_eq!(git(d, &["log", "--oneline"]).lines().count(), commits);
    }
}

// TUI-001: without a terminal nothing is drawn, the reason is on stderr, exit 1.
#[test]
fn tui_needs_a_terminal() {
    let r = repo(&[("app", ".")]);
    let out = devkit(r.path(), &["tui"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty(), "nothing is drawn");
    assert!(String::from_utf8_lossy(&out.stderr).contains("needs a terminal"));
}

// TUI-011: --port and --open need --serve; with it the terminal is still required.
#[test]
fn tui_serve_flags() {
    let r = repo(&[("app", ".")]);
    for flag in ["--port=9", "--open"] {
        let out = devkit(r.path(), &["tui", flag]);
        assert_eq!(out.status.code(), Some(2), "{flag} without --serve");
    }
    let out = devkit(r.path(), &["tui", "--serve", "--port", "0"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("needs a terminal"));
}

// TUI-003: a move on the terminal board writes what `task edit -s` writes.
#[test]
fn tui_move_matches_task_edit() {
    use devkit_tui::app::App;
    use devkit_tui::{KeyCode, KeyEvent, KeyModifiers};
    let (a, b) = (repo(&[("app", ".")]), repo(&[("app", ".")]));
    for r in [&a, &b] {
        let t = fs::read_to_string(ticket(r.path())).unwrap();
        fs::write(
            ticket(r.path()),
            t.replace(
                "dependencies: []\n---",
                "dependencies: []\nordinal: 1000\n---",
            ),
        )
        .unwrap();
    }
    let mut app = App::open(a.path(), None).unwrap();
    app.key(KeyEvent::new(KeyCode::Char('L'), KeyModifiers::SHIFT));
    ok(b.path(), &["task", "edit", "1", "-s", "In Progress"]);
    let bytes = |r: &Path| {
        fs::read_to_string(ticket(r))
            .unwrap()
            .lines()
            .filter(|l| !l.starts_with("updated_date"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert!(
        bytes(a.path()).contains("status: In Progress") && !bytes(a.path()).contains("ordinal")
    );
    assert_eq!(bytes(a.path()), bytes(b.path()));
}

// REL-010, REL-015, REL-016, REL-017, REL-018, REL-019, REL-020 through the binary; JSON against the schema.
#[test]
fn planned_releases() {
    let r = repo(&[("app", ".")]);
    let d = r.path();
    let toml = fs::read_to_string(d.join("devkit.toml")).unwrap();
    fs::write(
        d.join("devkit.toml"),
        toml.replace("path = \".\"\n", "path = \".\"\ntag = \"v{version}\"\n"),
    )
    .unwrap();
    ok(d, &["task", "edit", "1", "-l", "feat", "-s", "Done"]);
    ok(d, &["task", "create", "Half done", "-l", "feat"]);
    ok(d, &["task", "create", "Late", "-l", "feat", "-s", "Done"]);
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .args(args)
            .current_dir(d)
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}");
    };
    git(&["init", "-q"]);
    git(&["config", "user.email", "t@example.com"]);
    git(&["config", "user.name", "T"]);
    fs::write(d.join("a.rs"), "a").unwrap();
    git(&["add", "-A"]);
    git(&[
        "commit",
        "-q",
        "-m",
        "feat: a\n\nTask: TASK-1\nTask: TASK-3",
    ]);
    let v = validator();
    let valid = |args: &[&str]| {
        let out: serde_json::Value = serde_json::from_str(&ok(d, args)).unwrap();
        let errors: Vec<_> = v.iter_errors(&out).map(|e| e.to_string()).collect();
        assert!(errors.is_empty(), "{args:?}: {errors:?}");
        out
    };

    let planned = ok(
        d,
        &[
            "release",
            "plan",
            "app",
            "0.1.0",
            "--title",
            "First",
            "--notes",
            "Draft notes",
        ],
    );
    assert!(
        planned.starts_with("Planned release 0.1.0 of app (backlog/releases/0.1.0.md)."),
        "{planned}"
    );
    assert!(d.join("backlog/releases/0.1.0.md").is_file());
    for id in ["1", "2"] {
        ok(d, &["task", "edit", id, "--release", "0.1.0"]);
    }
    let out = devkit(d, &["task", "edit", "3", "--release", "9.9.9"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("no planned release `9.9.9`"));
    assert!(ok(d, &["task", "1", "--plain"]).contains("Release: 0.1.0\n"));
    assert_eq!(
        ok(d, &["release", "list", "app"]),
        "0.1.0  v0.1.0  (planned)\n"
    );
    let j = valid(&["release", "list", "app", "--json"]);
    assert_eq!(j["releases"][0]["planned"], true);

    // REL-017: the plan against what the commits say.
    let review = ok(d, &["release", "notes", "app", "0.1.0"]);
    assert!(
        review.starts_with("# app 0.1.0 (planned, tag v0.1.0)\nFirst\n"),
        "{review}"
    );
    assert!(
        review.contains("\n## Ready\n\n- TASK-1 app one\n"),
        "{review}"
    );
    assert!(
        review.contains("\n## Not finished\n\n- TASK-2 Half done [To Do]\n"),
        "{review}"
    );
    assert!(
        review.contains("\n## Not planned (named by unreleased commits)\n\n- TASK-3 Late [Done]\n"),
        "{review}"
    );
    assert!(
        review.ends_with("\n## Draft notes\n\nDraft notes\n"),
        "{review}"
    );
    let j = valid(&["release", "notes", "app", "0.1.0", "--json"]);
    assert_eq!(j["release"]["ready"][0]["id"], "TASK-1");
    assert_eq!(
        j["release"]["not_planned"][0]["release"],
        serde_json::Value::Null
    );

    // The version changes until the release is made, with its tickets.
    let renamed = ok(d, &["release", "plan", "app", "0.1.0", "--rename", "0.2.0"]);
    assert!(
        renamed.starts_with("Updated release 0.2.0 of app"),
        "{renamed}"
    );
    assert!(
        doc(&ticket(d))
            .frontmatter()
            .unwrap()
            .get_str("release")
            .unwrap()
            .unwrap()
            == "0.2.0"
    );

    // REL-019: the draft is the tag message; unfinished tickets lose their release.
    let made = valid(&["release", "create", "app", "0.2.0", "--json"]);
    assert_eq!(made["release"]["cleared"], serde_json::json!(["TASK-2"]));
    assert_eq!(made["release"]["added"], serde_json::json!(["TASK-3"]));
    assert!(ok(d, &["release", "notes", "app", "0.2.0"]).ends_with("\nDraft notes\n"));
    assert!(ok(d, &["task", "1", "--plain"]).contains("Release: 0.2.0\n"));
    assert!(!ok(d, &["task", "2", "--plain"]).contains("Release:"));
    assert_eq!(ok(d, &["release", "list", "app"]), "0.2.0  v0.2.0\n");
    let out = devkit(d, &["release", "plan", "app", "0.2.0", "--title", "x"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("is made"));

    // REL-020: from a milestone
    fs::create_dir_all(d.join("backlog/milestones")).unwrap();
    fs::write(
        d.join("backlog/milestones/m-0 - mvp.md"),
        "---\nid: m-0\ntitle: \"MVP\"\n---\n\n## Description\n\nMilestone: MVP\n",
    )
    .unwrap();
    assert!(ok(d, &["task", "3", "--plain"]).contains("Release: 0.2.0\n"));
    ok(d, &["task", "edit", "3", "-m", "m-0", "--release", ""]);
    let out = devkit(
        d,
        &[
            "release",
            "plan",
            "app",
            "0.3.0",
            "--from-milestone",
            "m-0",
            "--title",
            "x",
        ],
    );
    assert!(!out.status.success(), "the flags conflict");
    let promoted = ok(
        d,
        &["release", "plan", "app", "0.3.0", "--from-milestone", "m-0"],
    );
    assert!(
        promoted.starts_with("Planned release 0.3.0 of app"),
        "{promoted}"
    );
    assert!(
        promoted.contains("# app 0.3.0 (planned, tag v0.3.0)\nMVP\n"),
        "{promoted}"
    );
    assert!(ok(d, &["task", "3", "--plain"]).contains("Release: 0.3.0\n"));

    // REL-019: a shipped ticket nobody planned gets the version, and is named.
    ok(d, &["task", "create", "Unplanned", "-s", "Done"]);
    fs::write(d.join("a.rs"), "b").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "fix: b\n\nTask: TASK-4"]);
    let made = ok(d, &["release", "create", "app", "0.3.0"]);
    assert!(
        made.contains("\nShipped tickets in no release got 0.3.0: TASK-4.\n"),
        "{made}"
    );
}
