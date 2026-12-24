//! Relations collected from tickets, documents and tests across two systems.

use devkit_core::relations::{default_types, set_blockers};
use devkit_core::{End, Kind, TicketDoc, Workspace};
use std::fs;
use std::path::Path;

fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

fn ticket(id: &str, extra: &str) -> String {
    format!("---\nid: {id}\ntitle: {id}\n{extra}---\n")
}

fn repo(relation_config: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    write(
        r,
        "devkit.toml",
        &format!(
            "schema = 1\n[[system]]\nname = \"app\"\npath = \".\"\n[[system]]\nname = \"worker\"\npath = \"worker\"\ntests = [\"t/**/*.rs\"]\n{relation_config}"
        ),
    );
    write(
        r,
        "backlog/tasks/task-1 - One.md",
        &ticket(
            "TASK-1",
            "dependencies:\n  - TASK-2\nparent_task_id: TASK-3\nrelations:\n  - blocked by worker:TASK-1\n  - mitigates AUTH-001\n",
        ),
    );
    write(r, "backlog/tasks/task-2 - Two.md", &ticket("TASK-2", ""));
    write(r, "backlog/tasks/task-3 - Three.md", &ticket("TASK-3", ""));
    write(
        r,
        "worker/backlog/tasks/task-1 - W.md",
        &ticket("TASK-1", ""),
    );
    write(
        r,
        "docs/specs/auth.md",
        "---\ncode: AUTH\n---\n# Auth\n\n### AUTH-001: Lockout\nStatus: approved\nRefines: AUTH-002\nUses: worker:API-001\nThe system SHALL. Uses: NOT-1\n\n### AUTH-002: Sessions\nStatus: approved\n",
    );
    write(
        r,
        "worker/docs/specs/api.md",
        "---\ncode: API\n---\n# Api\n\n### API-001: Serve\nStatus: approved\n",
    );
    write(
        r,
        "docs/adr/0001-first.md",
        "# 0001. First\nStatus: Superseded by 0002\nSpecs: AUTH\n\n## Context\n",
    );
    write(
        r,
        "docs/adr/0002-second.md",
        "# 0002. Second\nStatus: Accepted\nSupersedes: 0001\nSpecs: AUTH-001\n",
    );
    write(
        r,
        "docs/design/login.md",
        "# Login\nSpecs: AUTH, CLI-404\n\nUses: AUTH-002 is body text.\n",
    );
    write(
        r,
        "tests/auth.rs",
        "// AUTH-001: lockout\nfn t() { \"AUTH-001\"; \"AUTH-999\"; \"UTF-8\"; }\n// worker:API-001\n",
    );
    write(r, "src/lib.rs", "/// AUTH-002\n");
    write(r, "worker/t/a/b/c.rs", "// API-001\n");
    write(r, "worker/t/a/notes.md", "API-001\n");
    dir
}

fn index(ws: &Workspace, system: &str, id: &str) -> usize {
    let found = ws.indices(system, id).unwrap();
    assert_eq!(found.len(), 1, "{system}:{id}");
    found[0]
}

/// The item's links as `name system:id` (`name ?ref` when missing), sorted.
fn links(ws: &Workspace, system: &str, id: &str) -> Vec<String> {
    links_of(ws, index(ws, system, id))
}

fn links_of(ws: &Workspace, item: usize) -> Vec<String> {
    let mut v: Vec<String> = ws
        .links(item)
        .iter()
        .map(|l| match l.other {
            End::Item(i) => format!("{} {}:{}", l.name, ws.items[*i].system, ws.items[*i].id),
            End::Missing(r) => format!("{} ?{r}", l.name),
        })
        .collect();
    v.sort();
    v
}

const CUSTOM: &str = "[[relation]]\nname = \"mitigates\"\nreverse = \"mitigated by\"\nfrom = [\"ticket\"]\nto = [\"requirement\"]\n";

// LINK-002: the default table applies when devkit.toml defines none.
#[test]
fn defaults_apply_without_configuration() {
    let r = repo("");
    let ws = Workspace::open(r.path()).unwrap();
    assert_eq!(ws.config.relations, default_types());
    assert!(links(&ws, "app", "TASK-2").contains(&"blocks app:TASK-1".to_string()));
    // Without the custom type, its relations: entry is a problem, not a relation.
    assert!(
        ws.problems
            .iter()
            .any(|p| p.message.contains("mitigates AUTH-001"))
    );
}

// LINK-001, LINK-003, LINK-006
#[test]
fn ticket_relations_from_both_ends() {
    let r = repo(CUSTOM);
    let ws = Workspace::open(r.path()).unwrap();
    assert!(ws.problems.is_empty(), "{:?}", ws.problems);
    assert_eq!(
        links(&ws, "app", "TASK-1"),
        [
            "blocked by app:TASK-2",
            "blocked by worker:TASK-1",
            "child app:TASK-3",
            "mitigates app:AUTH-001",
        ]
    );
    assert_eq!(links(&ws, "app", "TASK-3"), ["parent app:TASK-1"]);
    assert_eq!(links(&ws, "worker", "TASK-1"), ["blocks app:TASK-1"]);
    assert!(links(&ws, "app", "AUTH-001").contains(&"mitigated by app:TASK-1".to_string()));
}

// LINK-003: blockers written through set_blockers read back as relations.
#[test]
fn blockers_round_trip() {
    let r = repo("");
    let path = r.path().join("backlog/tasks/task-3 - Three.md");
    let mut doc = TicketDoc::parse(&fs::read_to_string(&path).unwrap());
    set_blockers(
        doc.frontmatter_mut().unwrap(),
        "app",
        &["TASK-2".into(), "worker:TASK-1".into()],
    )
    .unwrap();
    fs::write(&path, doc.render()).unwrap();
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("dependencies:\n  - TASK-2\n"), "{text}");
    assert!(
        text.contains("relations:\n  - blocked by worker:TASK-1\n"),
        "{text}"
    );
    let ws = Workspace::open(r.path()).unwrap();
    let l = links(&ws, "app", "TASK-3");
    assert!(
        l.contains(&"blocked by app:TASK-2".into())
            && l.contains(&"blocked by worker:TASK-1".into()),
        "{l:?}"
    );
}

// LINK-004, including the "design document covering a capability" scenario.
#[test]
fn header_lines_create_relations() {
    let r = repo("");
    let ws = Workspace::open(r.path()).unwrap();
    assert_eq!(
        links(&ws, "app", "AUTH-001"),
        [
            "covered by app:0001",
            "covered by app:0002",
            "covered by app:login",
            "refines app:AUTH-002",
            "uses worker:API-001",
            "verified by app:tests/auth.rs",
        ]
    );
    assert_eq!(
        links(&ws, "app", "0002"),
        ["covers app:AUTH-001", "supersedes app:0001"]
    );
    assert_eq!(
        links(&ws, "app", "0001"),
        [
            "covers app:AUTH-001",
            "covers app:AUTH-002",
            "superseded by app:0002"
        ]
    );
    let design = ws
        .items
        .iter()
        .position(|i| i.kind == Kind::Design)
        .unwrap();
    assert_eq!(
        links_of(&ws, design),
        [
            "covers ?CLI-404",
            "covers app:AUTH-001",
            "covers app:AUTH-002"
        ]
    );
}

// LINK-007
#[test]
fn design_documents_cite_the_adrs_they_link_to() {
    let r = repo("");
    let d = r.path();
    write(
        d,
        "worker/docs/adr/0001-w.md",
        "# 0001. W\nStatus: Accepted\n",
    );
    write(
        d,
        "docs/adr/0003-third.md",
        "# 0003. Third\nStatus: Accepted\n",
    );
    write(
        d,
        "docs/adr/0004-fourth.md",
        "# 0004. Fourth\nStatus: Accepted\n",
    );
    let doc = [
        "# Links",
        "Cites: 0003",
        "",
        "[ADR 0002](../../adr/0002-second.md) and [it](../../adr/0002-second.md#context),",
        "[ADR 0003](../../adr/0003-third.md), [t](../../adr/0004-fourth.md \"Fourth\"),",
        "[w](<../../../worker/docs/adr/0001-w.md>), [gone](../../adr/0009-gone.md).",
        "",
        // none of these is a link to an ADR's file
        "[web](https://example.com/docs/adr/0001-first.md), [folder](../../adr/), [spec](../../specs/auth.md),",
        "[figure](../../adr/0001-fig.svg), [nested](../../adr/old/0001-x.md), `[code](../../adr/0001-first.md)`",
        "",
        "~~~\n[ADR 0001](../../adr/0001-first.md)\n~~~",
        "````\n```\n[ADR 0001](../../adr/0001-first.md)\n```\n````",
        "",
    ];
    write(d, "docs/design/sub/links.md", &doc.join("\n"));
    let ws = Workspace::open(d).unwrap();
    let doc = ws.items.iter().position(|i| i.id == "sub/links").unwrap();
    assert_eq!(
        links_of(&ws, doc),
        [
            "cites ?docs/adr/0009-gone.md",
            "cites app:0002",
            "cites app:0003",
            "cites app:0004",
            "cites worker:0001"
        ]
    );
    assert!(links(&ws, "app", "0002").contains(&"cited by app:sub/links".to_string()));
    let gone: Vec<_> = devkit_core::check::check(&ws, &Default::default())
        .into_iter()
        .filter(|f| f.path == "docs/design/sub/links.md")
        .collect();
    assert_eq!(gone.len(), 1, "{gone:?}");
    assert_eq!((gone[0].rule, gone[0].line), ("CHECK-002", 6));
}

// LINK-005
#[test]
fn test_files_verify_requirements_they_name() {
    let r = repo("");
    let ws = Workspace::open(r.path()).unwrap();
    let tests: Vec<_> = ws
        .items
        .iter()
        .filter(|i| i.kind == Kind::Test)
        .map(|i| i.id.as_str())
        .collect();
    assert_eq!(tests, ["tests/auth.rs", "worker/t/a/b/c.rs"]);
    let t = ws
        .items
        .iter()
        .position(|i| i.id == "tests/auth.rs")
        .unwrap();
    assert_eq!(
        links_of(&ws, t),
        ["verifies app:AUTH-001", "verifies worker:API-001"]
    );
    let first = ws
        .relations
        .iter()
        .find(|r| r.from == End::Item(t))
        .unwrap();
    assert_eq!(first.line, 1);
    assert_eq!(
        links(&ws, "worker", "API-001").len(),
        3,
        "{:?}",
        links(&ws, "worker", "API-001")
    );
    assert!(
        links(&ws, "app", "AUTH-002")
            .iter()
            .all(|l| !l.starts_with("verified by"))
    );
}
