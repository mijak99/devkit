//! WEB-002: why a move does not happen.

use devkit_core::Workspace;
use devkit_core::tickets::{self, MoveError};
use std::fs;

fn repo() -> tempfile::TempDir {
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
        "task_prefix: \"task\"\ndefault_status: \"To Do\"\nstatuses: [\"To Do\", \"Done\"]\n",
    )
    .unwrap();
    fs::write(
        r.join("backlog/tasks/task-1 - One.md"),
        "---\nid: TASK-1\ntitle: One\nstatus: To Do\nlabels: []\n---\n",
    )
    .unwrap();
    dir
}

#[test]
fn a_refusal_and_a_failure_are_told_apart() {
    let dir = repo();
    let ws = Workspace::open(dir.path()).unwrap();
    let sys = ws.system("app").unwrap();
    let item = ws.items.iter().find(|i| i.id == "TASK-1").unwrap();
    let refused = tickets::move_ticket(&ws, sys, item, "Nope", None, None);
    assert!(
        matches!(&refused, Err(MoveError::Refused(m)) if m.contains("unknown status `Nope`; statuses: To Do, Done")),
        "{refused:?}"
    );
    // The same status as the ticket's own is allowed even when unlisted: it
    // is a reorder, and with no neighbours there is nothing to write.
    let (status, changes) = tickets::move_ticket(&ws, sys, item, "to do", None, None).unwrap();
    assert_eq!((status.as_str(), changes.len()), ("To Do", 0));
    fs::remove_file(dir.path().join(&item.path)).unwrap();
    let failed = tickets::move_ticket(&ws, sys, item, "Done", None, None);
    assert!(matches!(failed, Err(MoveError::Failed(_))), "{failed:?}");
}
