//! Searching the same files again.

use devkit_core::Workspace;
use devkit_core::search::{Filter, Query, search};
use std::fs;
use std::time::Duration;

// CLI-009, WEB-006, TUI-006: changed text is found. A file is read again only
// when its modification time or length changed (docs/design/web.md, Search),
// also after the workspace is reopened.
#[test]
fn a_query_reads_only_changed_files() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    fs::write(
        r.join("devkit.toml"),
        "schema = 1\n[[system]]\nname = \"app\"\npath = \".\"\n",
    )
    .unwrap();
    fs::create_dir_all(r.join("backlog/tasks")).unwrap();
    let path = r.join("backlog/tasks/task-1 - One.md");
    let ticket =
        |body: &str| format!("---\nid: TASK-1\ntitle: One\nstatus: To Do\n---\n\n{body}\n");
    let found = |word: &str| {
        let ws = Workspace::open(r).unwrap();
        let q = Query::new(word, None, vec!["app".into()], Filter::default()).unwrap();
        search(&ws, &q).len()
    };

    fs::write(&path, ticket("apple")).unwrap();
    assert_eq!(found("apple"), 1);

    // Other text behind the same time and length shows whether it is read.
    let modified = fs::metadata(&path).unwrap().modified().unwrap();
    let set_modified = |t| {
        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(t).unwrap();
    };
    fs::write(&path, ticket("grape")).unwrap();
    set_modified(modified);
    assert_eq!((found("apple"), found("grape")), (1, 0), "not read again");

    set_modified(modified + Duration::from_secs(1));
    assert_eq!((found("apple"), found("grape")), (0, 1), "changed time");

    fs::write(&path, ticket("grape and cherry")).unwrap();
    set_modified(modified + Duration::from_secs(1));
    assert_eq!(found("cherry"), 1, "changed length");

    fs::remove_file(&path).unwrap();
    assert_eq!(found("cherry"), 0);
}
