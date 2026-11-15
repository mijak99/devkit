//! The walk behind a `tests` pattern, remembered by a long-running process.
//! This file holds one test: the setting is global to the process.

use devkit_core::Workspace;
use devkit_core::workspace::remember_walks;
use std::fs;
use std::time::Duration;

// WEB-005: a file added after a walk shows up once the remembered walk expires.
#[test]
fn a_remembered_walk_is_reused_until_it_expires() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    fs::write(
        r.join("devkit.toml"),
        "schema = 1\n[[system]]\nname = \"app\"\npath = \".\"\ntests = [\"**/*.test.ts\"]\n",
    )
    .unwrap();
    fs::create_dir_all(r.join("src/a")).unwrap();
    fs::write(r.join("src/a/one.test.ts"), "// AUTH-001\n").unwrap();
    let (config, _) = Workspace::read_config(r).unwrap();
    let tests = || Workspace::sources(r, &config).len();

    // Off by default: every read walks.
    assert_eq!(tests(), 1);
    fs::write(r.join("src/a/two.test.ts"), "").unwrap();
    assert_eq!(tests(), 2);

    remember_walks(Duration::from_millis(500));
    assert_eq!(tests(), 2);
    fs::write(r.join("src/a/three.test.ts"), "").unwrap();
    assert_eq!(tests(), 2, "the remembered walk is reused");
    std::thread::sleep(Duration::from_millis(600));
    assert_eq!(tests(), 3, "the walk is repeated once it expires");
}
