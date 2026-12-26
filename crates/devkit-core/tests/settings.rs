//! Configuration edits (WEB-009) against a temporary repository.

use devkit_core::settings::{self, BacklogSettings, Milestone, System};
use devkit_core::{RelationType, Workspace};
use std::fs;
use std::path::Path;

const TOML: &str = "schema = 1\n# the app\n[[system]]\nname = \"app\"\npath = \".\"\ntag = \"v{version}\"\n\n[[system]]\nname = \"worker\"\npath = \"worker\"\n\n[check]\n# kept\nadr_baseline = \"abc\"\n";
const CONFIG: &str = "project_name: \"x\"\ndefault_status: \"To Do\"\nstatuses: [\"To Do\", \"Review\", \"Done\"]\nlabels: [\"feat\", \"fix\"]\nauto_open_browser: true\n";

fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    write(r, "devkit.toml", TOML);
    write(r, "backlog/config.yml", CONFIG);
    write(
        r,
        "backlog/tasks/task-1 - One.md",
        "---\nid: TASK-1\ntitle: One\nstatus: Review\nlabels: [fix]\nmilestone: m-1\ndependencies: [TASK-2]\n---\n",
    );
    write(
        r,
        "backlog/tasks/task-2 - Two.md",
        "---\nid: TASK-2\ntitle: Two\nstatus: To Do\nlabels: []\n---\n",
    );
    write(
        r,
        "backlog/archive/tasks/task-3 - Three.md",
        "---\nid: TASK-3\ntitle: Three\nstatus: Old\nlabels: [feat]\nmilestone: m-2\n---\n",
    );
    write(
        r,
        "backlog/milestones/m-1 - mvp.md",
        "---\nid: m-1\ntitle: \"MVP\"\n---\n\n## Description\n\nMilestone: MVP\n",
    );
    write(
        r,
        "backlog/milestones/m-2 - later.md",
        "---\nid: m-2\ntitle: \"Later\"\n---\n",
    );
    write(
        r,
        "worker/backlog/tasks/task-1 - W.md",
        "---\nid: TASK-1\ntitle: W\nstatus: To Do\nlabels: []\n---\n",
    );
    dir
}

fn backlog(statuses: &[&str], default: &str, labels: &[&str]) -> BacklogSettings {
    let v = |l: &[&str]| l.iter().map(|s| s.to_string()).collect();
    BacklogSettings {
        statuses: v(statuses),
        default_status: default.into(),
        labels: v(labels),
    }
}

// WEB-009: "Removing a status in use"
#[test]
fn statuses_and_labels() {
    let dir = repo();
    let ws = Workspace::open(dir.path()).unwrap();
    let app = ws.system("app").unwrap();
    let edit = |s: &BacklogSettings| settings::backlog(&ws, app, CONFIG, s);

    let err = edit(&backlog(&["To Do", "Done"], "To Do", &["feat", "fix"])).unwrap_err();
    assert!(err.contains("`Review` is used by TASK-1"), "{err}");
    let err = edit(&backlog(&["To Do", "Review", "Done"], "To Do", &["feat"])).unwrap_err();
    assert!(err.contains("label `fix` is used by TASK-1"), "{err}");
    let err = edit(&backlog(&["To Do", "to do"], "To Do", &[])).unwrap_err();
    assert!(err.contains("listed twice"), "{err}");
    let err = edit(&backlog(&["To Do", "Review"], "Doing", &["fix"])).unwrap_err();
    assert!(err.contains("not one of the statuses"), "{err}");

    // Unchanged: same bytes. An archived ticket's label does not hold it.
    assert_eq!(
        edit(&backlog(
            &["To Do", "Review", "Done"],
            "To Do",
            &["feat", "fix"]
        ))
        .unwrap(),
        CONFIG
    );
    assert_eq!(
        edit(&backlog(
            &["Review", "To Do", "Done", "Blocked"],
            "review",
            &["fix"]
        ))
        .unwrap(),
        "project_name: \"x\"\ndefault_status: \"Review\"\nstatuses: [\"Review\", \"To Do\", \"Done\", \"Blocked\"]\nlabels: [\"fix\"]\nauto_open_browser: true\n"
    );
}

#[test]
fn milestones() {
    let dir = repo();
    let ws = Workspace::open(dir.path()).unwrap();
    let app = ws.system("app").unwrap();
    let m = |id: Option<&str>, title: &str| Milestone {
        id: id.map(String::from),
        title: title.into(),
    };

    let err = settings::milestones(&ws, app, &[m(Some("m-2"), "Later")]).unwrap_err();
    assert!(err.contains("`m-1` is used by TASK-1"), "{err}");

    // m-2 is named only by an archived ticket; m-1 by ID, so renaming it is fine.
    let changes = settings::milestones(
        &ws,
        app,
        &[m(Some("m-1"), "First release"), m(None, "Next")],
    )
    .unwrap();
    ws.write_all(&changes).unwrap();
    let r = dir.path();
    assert_eq!(
        fs::read_to_string(r.join("backlog/milestones/m-1 - mvp.md")).unwrap(),
        "---\nid: m-1\ntitle: \"First release\"\n---\n\n## Description\n\nMilestone: MVP\n"
    );
    assert!(
        r.join("backlog/archive/milestones/m-2 - later.md")
            .is_file()
    );
    assert!(!r.join("backlog/milestones/m-2 - later.md").exists());
    assert_eq!(
        fs::read_to_string(r.join("backlog/milestones/m-3 - next.md")).unwrap(),
        "---\nid: m-3\ntitle: \"Next\"\n---\n\n## Description\n\nMilestone: Next\n"
    );
}

// WEB-009, WEB-011: a milestone is archived while only finished tickets name it, and not
// while an unfinished one does; adding and closing one are the same edit as in the settings.
#[test]
fn closing_and_adding_milestones() {
    let dir = repo();
    let r = dir.path();
    let ws = Workspace::open(r).unwrap();
    let app = ws.system("app").unwrap();

    let err = settings::close_milestone(&ws, app, "m-1", None)
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("`m-1` is used by TASK-1") && err.contains("unfinished"),
        "{err}"
    );
    assert!(settings::close_milestone(&ws, app, "m-9", None).is_err());

    write(
        r,
        "backlog/tasks/task-1 - One.md",
        "---\nid: TASK-1\ntitle: One\nstatus: done\nlabels: [fix]\nmilestone: MVP\ndependencies: [TASK-2]\n---\n",
    );
    let ws = Workspace::open(r).unwrap();
    let app = ws.system("app").unwrap();
    // A finished ticket does not hold an archive, but it still holds a rename.
    let keep = |id: &str, title: &str| Milestone {
        id: Some(id.into()),
        title: title.into(),
    };
    let err =
        settings::milestones(&ws, app, &[keep("m-1", "Other"), keep("m-2", "Later")]).unwrap_err();
    assert!(err.contains("renamed") && err.contains("TASK-1"), "{err}");
    settings::close_milestone(&ws, app, "m-1", None).unwrap();
    assert!(r.join("backlog/archive/milestones/m-1 - mvp.md").is_file());
    assert!(!r.join("backlog/milestones/m-1 - mvp.md").exists());
    assert!(
        fs::read_to_string(r.join("backlog/tasks/task-1 - One.md"))
            .unwrap()
            .contains("milestone: MVP"),
        "the ticket keeps its value"
    );

    let ws = Workspace::open(r).unwrap();
    let app = ws.system("app").unwrap();
    assert!(settings::add_milestone(&ws, app, "  ").is_err());
    assert_eq!(settings::add_milestone(&ws, app, "Next").unwrap().0, "m-3");

    // One that changed after a person was asked, and two that share an ID, are left alone.
    let ws = Workspace::open(r).unwrap();
    let app = ws.system("app").unwrap();
    let was = fs::read_to_string(r.join("backlog/milestones/m-2 - later.md")).unwrap();
    assert!(settings::close_milestone(&ws, app, "m-2", Some("old")).is_err());
    let twin = was.replace("Later", "Twin");
    write(r, "backlog/milestones/m-2 - twin.md", &twin);
    let ws = Workspace::open(r).unwrap();
    let app = ws.system("app").unwrap();
    for refused in [
        settings::close_milestone(&ws, app, "m-2", None).unwrap_err(),
        settings::rename_milestone(&ws, app, "m-2", &was, "Soon").unwrap_err(),
    ] {
        assert!(
            refused.to_string().contains("both milestone `m-2`"),
            "{refused}"
        );
    }
    assert_eq!(
        fs::read_to_string(r.join("backlog/milestones/m-2 - later.md")).unwrap(),
        was
    );
    assert!(
        r.join("backlog/milestones/m-3 - next.md").is_file(),
        "the next ID counts the closed milestone"
    );
}

fn systems(ws: &Workspace) -> Vec<System> {
    ws.config
        .systems
        .iter()
        .map(|s| System {
            name: s.name.clone(),
            path: s.path.to_string_lossy().replace('\\', "/"),
            tag: s.tag.clone(),
            tests: s.tests.clone(),
        })
        .collect()
}

// WEB-009: "Duplicate system path"
#[test]
fn systems_and_relation_types() {
    let dir = repo();
    let ws = Workspace::open(dir.path()).unwrap();
    let rel = ws.config.relations.clone();
    let edit = |s: &[System], r: &[RelationType]| settings::devkit(&ws, TOML, s, r);

    // Unchanged: same bytes, comments and [check] included.
    assert_eq!(edit(&systems(&ws), &rel).unwrap(), TOML);

    let mut s = systems(&ws);
    s[0].tag = Some("app-{version}".into());
    s.push(System {
        name: "docs".into(),
        path: "docs-site".into(),
        tag: None,
        tests: vec![],
    });
    let out = edit(&s, &rel).unwrap();
    assert!(out.contains("# the app\n"), "{out}");
    assert!(out.contains("tag = \"app-{version}\""), "{out}");
    assert!(out.contains("# kept\nadr_baseline"), "{out}");
    assert!(
        out.contains("name = \"docs\"\npath = \"docs-site\""),
        "{out}"
    );

    let mut s = systems(&ws);
    s[1].path = "./".into();
    let err = edit(&s, &rel).unwrap_err();
    assert!(
        err.contains("systems `app` and `worker` have the same path"),
        "{err}"
    );

    let mut s = systems(&ws);
    s[0].tag = Some("v1".into());
    assert!(edit(&s, &rel).unwrap_err().contains("{version}"));

    // Removing a system, or moving its path, would orphan its tickets.
    let err = edit(&systems(&ws)[..1], &rel).unwrap_err();
    assert!(
        err.contains("TASK-1 (worker/backlog/tasks/task-1 - W.md) would no longer belong"),
        "{err}"
    );
    let mut s = systems(&ws);
    s[1].path = "elsewhere".into();
    assert!(
        edit(&s, &rel)
            .unwrap_err()
            .contains("would no longer belong")
    );

    // A built-in type in use cannot be renamed away; an added one round-trips.
    let mut r = rel.clone();
    let blocks = r.iter_mut().find(|t| t.name == "blocks").unwrap();
    blocks.reverse = "held up by".into();
    let err = edit(&systems(&ws), &r).unwrap_err();
    assert!(err.contains("`blocks` relation"), "{err}");
    let mut r = rel.clone();
    r.push(RelationType {
        name: "mitigates".into(),
        reverse: "mitigated by".into(),
        from: vec!["ticket".into()],
        to: vec!["requirement".into()],
    });
    let out = edit(&systems(&ws), &r).unwrap();
    assert!(
        out.ends_with("[[relation]]\nname = \"mitigates\"\nreverse = \"mitigated by\"\nfrom = [\"ticket\"]\nto = [\"requirement\"]\n"),
        "{out}"
    );
}
