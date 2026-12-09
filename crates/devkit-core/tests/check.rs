//! Each check rule against a passing and a failing fixture.

use devkit_core::Workspace;
use devkit_core::check::{Finding, Options, Severity, check};
use std::fs;
use std::path::Path;
use std::process::Command;

fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

fn ticket(id: &str, status: &str, body: &str) -> String {
    format!("---\nid: {id}\ntitle: {id}\nstatus: {status}\n---\n{body}")
}

const DONE_BODY: &str = "\n## Acceptance Criteria\n<!-- AC:BEGIN -->\n- [x] #1 Works\n<!-- AC:END -->\n\n## Final Summary\n\n<!-- SECTION:FINAL_SUMMARY:BEGIN -->\nDone it.\n<!-- SECTION:FINAL_SUMMARY:END -->\n";

/// A repository every rule passes.
fn clean() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    write(
        r,
        "devkit.toml",
        "schema = 1\n[[system]]\nname = \"app\"\npath = \".\"\n",
    );
    write(
        r,
        "backlog/tasks/task-1 - One.md",
        &ticket("TASK-1", "To Do", ""),
    );
    write(
        r,
        "backlog/tasks/task-2 - Two.md",
        &ticket("TASK-2", "Done", DONE_BODY),
    );
    write(
        r,
        "docs/specs/auth.md",
        "---\ncode: AUTH\n---\n# Auth\n\n### AUTH-001: Lockout\nStatus: approved\nThe system SHALL lock.\n\n### AUTH-002: Later\nStatus: future\n",
    );
    write(r, "tests/auth.rs", "// AUTH-001\n");
    write(
        r,
        "docs/adr/0001-first.md",
        "# 0001. First\nStatus: Superseded by 0002\nSpecs: AUTH-001\n\n## Decision\nA.\n",
    );
    write(
        r,
        "docs/adr/0002-second.md",
        "# 0002. Second\nStatus: Accepted\nSupersedes: 0001\n\n## Decision\nB.\n",
    );
    write(
        r,
        "docs/design/auth.md",
        "# Auth\nSpecs: AUTH\n\nLocks after `previously` failed tries; see `TASK-1` in code.\n\n```\nnow in code\n```\n",
    );
    dir
}

fn run(r: &Path, opts: &Options) -> Vec<Finding> {
    check(&Workspace::open(r).unwrap(), opts)
}

/// `path:line message` for each finding of `rule`.
fn of(r: &Path, rule: &str) -> Vec<String> {
    of_with(r, rule, &Options::default())
}

fn of_with(r: &Path, rule: &str, opts: &Options) -> Vec<String> {
    run(r, opts)
        .into_iter()
        .filter(|f| f.rule == rule)
        .map(|f| format!("{}:{} {}", f.path, f.line, f.message))
        .collect()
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

fn repo_with_git() -> tempfile::TempDir {
    let dir = clean();
    let r = dir.path();
    git(r, &["init", "-q"]);
    git(r, &["config", "user.email", "t@example.com"]);
    git(r, &["config", "user.name", "T"]);
    git(r, &["config", "core.autocrlf", "false"]);
    commit(r, "chore: start\n\nTask: TASK-1");
    dir
}

fn commit(r: &Path, message: &str) {
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "--allow-empty", "-m", message]);
}

fn head(r: &Path) -> String {
    let out = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(r)
        .output()
        .unwrap();
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

#[test]
fn clean_repository_has_no_findings() {
    let r = repo_with_git();
    let f = run(r.path(), &Options::default());
    assert!(f.is_empty(), "{f:#?}");
}

// CHECK-002
#[test]
fn dangling_references() {
    let r = clean();
    let d = r.path();
    assert!(of(d, "CHECK-002").is_empty());
    write(
        d,
        "backlog/tasks/task-1 - One.md",
        "---\nid: TASK-1\ntitle: One\ndependencies:\n  - TASK-99\n---\n",
    );
    assert_eq!(
        of(d, "CHECK-002"),
        ["backlog/tasks/task-1 - One.md:1 `blocks` reference TASK-99 names no item"]
    );
}

// CHECK-003
#[test]
fn duplicate_ids() {
    let r = clean();
    let d = r.path();
    assert!(of(d, "CHECK-003").is_empty());
    write(
        d,
        "backlog/tasks/task-1 - Copy.md",
        &ticket("task-1", "To Do", ""),
    );
    let f = of(d, "CHECK-003");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].contains("task-1 - Copy.md") && f[0].contains("task-1 - One.md"),
        "{f:?}"
    );
}

// CHECK-004
#[test]
fn accepted_adrs_change_only_by_supersession_or_migration() {
    let r = repo_with_git();
    let d = r.path();
    let adr = "docs/adr/0002-second.md";
    assert!(of(d, "CHECK-004").is_empty());

    write(
        d,
        adr,
        "# 0002. Second\nStatus: Accepted\nSupersedes: 0001\n\n## Decision\nB, changed.\n",
    );
    assert_eq!(of(d, "CHECK-004").len(), 1, "uncommitted change");
    commit(d, "docs: edit\n\nTask: TASK-1");
    let f = of(d, "CHECK-004");
    assert!(
        f.len() == 1 && f[0].contains("after it was accepted"),
        "{f:?}"
    );

    // A baseline at or after the edit accepts it.
    let toml = fs::read_to_string(d.join("devkit.toml")).unwrap();
    write(
        d,
        "devkit.toml",
        &format!("{toml}[check]\nadr_baseline = \"{}\"\n", head(d)),
    );
    commit(d, "chore: baseline\n\nTask: TASK-1");
    assert!(of(d, "CHECK-004").is_empty());

    // Supersession and migration commits are allowed changes.
    write(
        d,
        adr,
        "# 0002. Second\nStatus: Superseded by 0003\nSupersedes: 0001\n\n## Decision\nB, changed.\n",
    );
    commit(d, "docs: supersede\n\nTask: TASK-1");
    write(
        d,
        adr,
        "# 0002. Second\nStatus: Superseded by 0003\nRefines: AUTH-001\n\n## Decision\nB, changed.\n",
    );
    commit(d, "chore: migrate headers\n\nMigration: 0002-headers");
    assert!(of(d, "CHECK-004").is_empty());

    write(
        d,
        "devkit.toml",
        &format!("{toml}[check]\nadr_baseline = \"nope\"\n"),
    );
    assert!(of(d, "CHECK-004")[0].contains("not a commit"));
}

// CHECK-004: a CRLF checkout of committed LF text is not a change
#[test]
fn adr_line_endings_are_not_changes() {
    let r = repo_with_git();
    let d = r.path();
    let adr = "docs/adr/0002-second.md";
    let crlf = |s: &str| s.replace('\n', "\r\n");
    let text = fs::read_to_string(d.join(adr)).unwrap();
    write(d, adr, &crlf(&text));
    assert!(of(d, "CHECK-004").is_empty());

    // Superseding through a CRLF file is still the allowed change.
    write(
        d,
        adr,
        &crlf(&text.replace("Accepted", "Superseded by 0003")),
    );
    assert!(of(d, "CHECK-004").is_empty());

    // CRLF committed in history is no change either.
    write(d, adr, &crlf(&text));
    commit(d, "chore: crlf\n\nTask: TASK-1");
    assert!(of(d, "CHECK-004").is_empty());

    // A content change in a CRLF file is still reported.
    write(d, adr, &crlf(&text.replace("B.", "B, changed.")));
    assert_eq!(of(d, "CHECK-004").len(), 1);
}

// CHECK-005
#[test]
fn supersession_both_ways() {
    let r = clean();
    let d = r.path();
    assert!(of(d, "CHECK-005").is_empty());
    write(
        d,
        "docs/adr/0001-first.md",
        "# 0001. First\nStatus: Accepted\n",
    );
    write(
        d,
        "docs/adr/0003-third.md",
        "# 0003. Third\nStatus: Superseded by 0002\n",
    );
    let f = of(d, "CHECK-005");
    assert_eq!(f.len(), 2, "{f:?}");
    assert!(
        f[0].starts_with("docs/adr/0002-second.md:3 0002 supersedes 0001"),
        "{f:?}"
    );
    assert!(
        f[1].starts_with("docs/adr/0003-third.md:1 reads `Superseded by 0002`"),
        "{f:?}"
    );
}

// CHECK-006, including the configurable word list
#[test]
fn end_state_prose() {
    let r = clean();
    let d = r.path();
    assert!(of(d, "CHECK-006").is_empty());
    write(
        d,
        "docs/design/auth.md",
        "# Auth\n\nIt previously locked; TASK-3 changed it.\nIt formerly did.\nNowhere is fine.\n",
    );
    let f = of(d, "CHECK-006");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].starts_with("docs/design/auth.md:3 `previously`, a ticket ID (TASK-n)"),
        "{f:?}"
    );
    let toml = fs::read_to_string(d.join("devkit.toml")).unwrap();
    write(
        d,
        "devkit.toml",
        &format!("{toml}[check]\nend_state_words = [\"formerly\"]\n"),
    );
    let f = of(d, "CHECK-006");
    assert_eq!(f.len(), 2, "{f:?}");
    assert!(
        f[0].starts_with("docs/design/auth.md:3 a ticket ID")
            && f[1].starts_with("docs/design/auth.md:4 `formerly`"),
        "{f:?}"
    );
}

// CHECK-007
#[test]
fn unverified_requirements() {
    let r = clean();
    let d = r.path();
    assert!(of(d, "CHECK-007").is_empty());
    fs::remove_file(d.join("tests/auth.rs")).unwrap();
    let f = run(d, &Options::default());
    let u: Vec<_> = f.iter().filter(|f| f.rule == "CHECK-007").collect();
    assert_eq!(u.len(), 1, "AUTH-002 is future: {u:?}");
    assert_eq!(u[0].severity, Severity::Warning);
    assert_eq!(u[0].message, "AUTH-001 has no test naming it");
}

// CHECK-008
#[test]
fn commit_references() {
    let r = repo_with_git();
    let d = r.path();
    let base = head(d);
    let since = Options {
        since: Some(base.clone()),
        ..Options::default()
    };
    commit(d, "feat: trailer\n\nTask: TASK-1\nReq: AUTH-001");
    commit(d, "feat: subject [TASK-2] [AUTH-001]");
    assert!(of_with(d, "CHECK-008", &since).is_empty());
    commit(d, "chore: nothing");
    commit(d, "feat: wrong\n\nTask: TASK-99");
    commit(d, "feat: wrong req [TASK-1]\n\nReq: AUTH-404");
    let f = of_with(d, "CHECK-008", &since);
    assert_eq!(f.len(), 3, "{f:?}");
    assert!(
        f.iter()
            .any(|m| m.ends_with("\"chore: nothing\" has no `Task:` trailer")),
        "{f:?}"
    );
    assert!(
        f.iter()
            .any(|m| m.ends_with("`Task: TASK-99` names no item")),
        "{f:?}"
    );
    assert!(
        f.iter()
            .any(|m| m.ends_with("`Req: AUTH-404` names no item")),
        "{f:?}"
    );
    assert!(f.iter().all(|m| m.starts_with("commit ")), "{f:?}");
    assert!(
        of_with(
            d,
            "CHECK-008",
            &Options {
                since: Some("nope".into()),
                ..Options::default()
            }
        )[0]
        .contains("cannot list commits")
    );
}

// CHECK-009
#[test]
fn ticket_hand_over() {
    let r = clean();
    let d = r.path();
    assert!(of(d, "CHECK-009").is_empty());
    let open_ac =
        "\n## Acceptance Criteria\n<!-- AC:BEGIN -->\n- [x] #1 A\n- [ ] #2 B\n<!-- AC:END -->\n";
    write(
        d,
        "backlog/tasks/task-3 - Three.md",
        &ticket("TASK-3", "Review", open_ac),
    );
    write(
        d,
        "backlog/archive/tasks/task-4 - Four.md",
        &ticket("TASK-4", "Done", ""),
    );
    let f = of(d, "CHECK-009");
    assert_eq!(
        f,
        [
            "backlog/tasks/task-3 - Three.md:1 TASK-3 is in Review without a final summary",
            "backlog/tasks/task-3 - Three.md:1 TASK-3 is in Review with 1 of 2 acceptance criteria unchecked",
        ]
    );
}

// CHECK-011
#[test]
fn requirement_status_values() {
    let r = clean();
    let d = r.path();
    assert!(of(d, "CHECK-011").is_empty());
    write(
        d,
        "docs/specs/x.md",
        "---\ncode: X\n---\n# X\n\n### X-001: Draft\nStatus: draft\n\n### X-002: None\nThe system SHALL.\n",
    );
    assert_eq!(
        of(d, "CHECK-011"),
        [
            "docs/specs/x.md:6 X-001 has status `draft`; use approved or future",
            "docs/specs/x.md:9 X-002 has no `Status:` line; use approved or future",
        ]
    );
}
