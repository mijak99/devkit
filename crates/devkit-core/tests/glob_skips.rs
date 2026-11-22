//! LINK-005: a `**` in a `tests` pattern does not enter generated folders.

use devkit_core::Workspace;
use std::fs;

// LINK-005
#[test]
fn a_double_star_skips_generated_folders() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    fs::write(
        r.join("devkit.toml"),
        "schema = 1\n[[system]]\nname = \"app\"\npath = \".\"\ntests = [\"**/*.test.ts\"]\n",
    )
    .unwrap();
    for d in ["src", "node_modules/x", "target/debug", ".git/y", ".devkit"] {
        fs::create_dir_all(r.join(d)).unwrap();
        fs::write(r.join(d).join("a.test.ts"), "").unwrap();
    }
    let (config, _) = Workspace::read_config(r).unwrap();
    let found: Vec<_> = Workspace::sources(r, &config)
        .into_iter()
        .map(|s| s.path)
        .collect();
    assert_eq!(found, [std::path::PathBuf::from("src/a.test.ts")]);
}

// LINK-005: spelling out the folder's path reads it.
#[test]
fn a_pattern_that_spells_out_the_folder_reads_it() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    fs::write(
        r.join("devkit.toml"),
        "schema = 1\n[[system]]\nname = \"app\"\npath = \".\"\ntests = [\"node_modules/**/*.test.ts\"]\n",
    )
    .unwrap();
    fs::create_dir_all(r.join("node_modules/x")).unwrap();
    fs::write(r.join("node_modules/x/a.test.ts"), "").unwrap();
    let (config, _) = Workspace::read_config(r).unwrap();
    assert_eq!(Workspace::sources(r, &config).len(), 1);
}
