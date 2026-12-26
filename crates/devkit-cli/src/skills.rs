//! `devkit skills`: the embedded skills, installed where agent harnesses read
//! them (AGENT-001, AGENT-002, AGENT-007, AGENT-008).

use crate::common::slash;
use clap::Subcommand;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Claude Code reads the first; Codex, Cursor, GitHub Copilot, Gemini CLI and
/// OpenCode the second.
const FOLDERS: [&str; 2] = [".claude/skills", ".agents/skills"];

/// In each installed skill's folder: a hash and name per file devkit wrote.
const RECORD: &str = ".devkit-skill";

macro_rules! skill {
    ($name:literal: $($file:literal),+) => {
        ($name, &[$(($file, include_str!(concat!("../../../skills/", $name, "/", $file)))),+])
    };
}

type Files = [(&'static str, &'static str)];

/// Every skill: its folder name and its files.
const SKILLS: &[(&str, &Files)] = &[
    skill!("devkit": "SKILL.md"),
    skill!("flow-adr": "SKILL.md"),
    skill!("flow-deliver": "SKILL.md"),
    skill!("flow-design": "SKILL.md", "ux.md"),
    skill!("flow-review": "SKILL.md"),
    skill!("flow-spec": "SKILL.md"),
    skill!("flow-triage": "SKILL.md"),
];

#[derive(Subcommand)]
pub enum SkillsCmd {
    /// Write devkit's skills to .claude/skills and .agents/skills in your
    /// home folder; run it again after upgrading devkit.
    Install {
        /// Install in this repository instead of the home folder.
        #[arg(long)]
        project: bool,
        /// Also replace skills that were edited or that devkit did not write.
        #[arg(long)]
        force: bool,
    },
}

/// Installs under `project`, the repository root, or else the home folder.
pub fn install(project: Option<&Path>, force: bool) -> Result<(), String> {
    let root = match project {
        Some(p) => p.to_path_buf(),
        None => std::env::home_dir()
            .filter(|h| h.is_absolute())
            .ok_or("no home folder found; use --project to install in a repository")?,
    };
    let (mut skipped, mut failed) = (0, 0);
    for folder in FOLDERS {
        for (name, files) in SKILLS {
            let dir = root.join(folder).join(name);
            let what = install_one(&dir, files, force).unwrap_or_else(|e| {
                failed += 1;
                format!("failed: {e}")
            });
            skipped += usize::from(what.starts_with(SKIPPED));
            println!("{}: {what}", slash(&dir));
        }
    }
    match (skipped, failed) {
        (0, 0) => Ok(()),
        (_, 0) => Err(format!(
            "{skipped} skipped: edited, or not written by devkit; --force replaces them, except links"
        )),
        _ => Err(format!("{failed} failed, {skipped} skipped")),
    }
}

const SKIPPED: &str = "skipped";

fn install_one(dir: &Path, files: &Files, force: bool) -> Result<String, String> {
    // Writing through a link would change files outside the skills folder.
    if dir.is_symlink() {
        return Ok(format!("{SKIPPED} (a link)"));
    }
    // An install stopped at its start leaves an empty folder, or only the
    // record's temporary file.
    let existed = fs::read_dir(dir).is_ok_and(|d| {
        d.flatten()
            .any(|e| Path::new(&e.file_name()) != temp(Path::new(RECORD)))
    });
    let record = read(&dir.join(RECORD))?;
    let mut stale: Vec<(PathBuf, &str)> = Vec::new();
    let mut foreign = false;
    for (name, text) in files {
        let path = dir.join(name);
        let old = read(&path)?;
        if old.as_deref().is_some_and(|o| hash(o) == hash(text)) {
            continue;
        }
        foreign |= match (&old, &record) {
            (Some(o), Some(r)) => !r.lines().any(|l| l == line(name, o)),
            (_, None) => existed,
            (None, Some(_)) => false,
        };
        stale.push((path, text));
    }
    if foreign && !force {
        return Ok(SKIPPED.into());
    }
    fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let new: String = files.iter().map(|(n, t)| line(n, t) + "\n").collect();
    let old = record.unwrap_or_default();
    if !stale.is_empty() {
        // Old and new hashes while the files change, so that the next run
        // recognises an interrupted install as devkit's own.
        write(&dir.join(RECORD), &format!("{old}{new}"))?;
    }
    for (path, text) in &stale {
        write(path, text)?;
    }
    if !stale.is_empty() || old != new {
        write(&dir.join(RECORD), &new)?;
    }
    Ok(match (existed, stale.is_empty()) {
        (false, _) => "created",
        (true, false) => "updated",
        (true, true) => "unchanged",
    }
    .into())
}

fn line(name: &str, text: &str) -> String {
    format!("{:016x} {name}", hash(text))
}

/// FNV-1a over the text without carriage returns, which git may add to a
/// committed skill. Written out because std's hasher may differ between Rust
/// versions, and the record outlives the binary.
fn hash(text: &str) -> u64 {
    text.bytes()
        .filter(|b| *b != b'\r')
        .fold(0xcbf2_9ce4_8422_2325, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        })
}

/// A file's text; `None` when there is none.
fn read(path: &Path) -> Result<Option<String>, String> {
    match fs::read(path) {
        Ok(b) => Ok(Some(String::from_utf8_lossy(&b).into_owned())),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

fn temp(path: &Path) -> PathBuf {
    path.with_extension("devkit-tmp")
}

/// Replaces the file in one step, so it is never half written.
fn write(path: &Path, text: &str) -> Result<(), String> {
    let tmp = temp(path);
    fs::write(&tmp, text)
        .and_then(|()| fs::rename(&tmp, path))
        .map_err(|e| {
            let _ = fs::remove_file(&tmp);
            format!("{}: {e}", path.display())
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    // AGENT-001, AGENT-002
    #[test]
    fn skills_are_embedded_and_refer_to_each_other_by_name() {
        let on_disk = fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../skills"))
            .unwrap()
            .count();
        assert_eq!(on_disk, SKILLS.len());
        for (name, files) in SKILLS {
            let text = files[0].1.replace('\r', "");
            assert!(
                text.starts_with(&format!("---\nname: {name}\ndescription: ")),
                "{name}"
            );
            for (file, text) in *files {
                assert!(!text.contains("`backlog "), "{name}/{file}");
                assert!(!text.contains("flow:"), "{name}/{file}");
                for r in text.split("`flow-").skip(1) {
                    let r = format!("flow-{}", r.split('`').next().unwrap());
                    assert!(SKILLS.iter().any(|(n, _)| *n == r), "{name}/{file}: {r}");
                }
            }
        }
    }

    // AGENT-007: files of an older version are recognised by its record.
    #[test]
    fn an_older_version_is_updated() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("flow-x");
        assert_eq!(
            install_one(&dir, &[("SKILL.md", "old\n")], false),
            Ok("created".into())
        );
        // As git checks it out with core.autocrlf.
        fs::write(dir.join("SKILL.md"), "old\r\n").unwrap();
        let new: &Files = &[("SKILL.md", "new\n"), ("extra.md", "more\n")];
        assert_eq!(install_one(&dir, new, false), Ok("updated".into()));
        assert_eq!(fs::read_to_string(dir.join("SKILL.md")).unwrap(), "new\n");
        assert_eq!(fs::read_to_string(dir.join("extra.md")).unwrap(), "more\n");
        assert_eq!(install_one(&dir, new, false), Ok("unchanged".into()));
    }

    // AGENT-008
    #[test]
    fn edited_and_foreign_skills_are_kept_without_force() {
        let tmp = tempfile::tempdir().unwrap();
        let files: &Files = &[("SKILL.md", "ours\n")];
        for recorded in [true, false] {
            let dir = tmp.path().join(recorded.to_string());
            if recorded {
                install_one(&dir, files, false).unwrap();
            }
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("SKILL.md"), "mine\n").unwrap();
            fs::write(dir.join("notes.md"), "mine\n").unwrap();
            assert_eq!(install_one(&dir, files, false), Ok(SKIPPED.into()));
            assert_eq!(fs::read_to_string(dir.join("SKILL.md")).unwrap(), "mine\n");
            assert_eq!(install_one(&dir, files, true), Ok("updated".into()));
            assert_eq!(fs::read_to_string(dir.join("SKILL.md")).unwrap(), "ours\n");
            assert_eq!(fs::read_to_string(dir.join("notes.md")).unwrap(), "mine\n");
        }
    }

    // AGENT-007: finished by the next run, also of another version.
    #[test]
    fn an_interrupted_install_is_finished_by_the_next() {
        let tmp = tempfile::tempdir().unwrap();
        let old: &Files = &[("SKILL.md", "old\n"), ("ux.md", "old ux\n")];
        let new: &Files = &[("SKILL.md", "new\n"), ("ux.md", "new ux\n")];
        let next: &Files = &[("SKILL.md", "next\n"), ("ux.md", "next ux\n")];

        // Stopped before the first record was in place.
        let dir = tmp.path().join("start");
        fs::create_dir(&dir).unwrap();
        assert_eq!(install_one(&dir, new, false), Ok("created".into()));
        let dir = tmp.path().join("record");
        fs::create_dir(&dir).unwrap();
        fs::write(temp(&dir.join(RECORD)), "half").unwrap();
        assert_eq!(install_one(&dir, new, false), Ok("created".into()));

        // Stopped after the first of two files, by a folder in the way of the
        // second one's temporary file.
        let dir = tmp.path().join("files");
        install_one(&dir, old, false).unwrap();
        fs::create_dir(temp(&dir.join("ux.md"))).unwrap();
        assert!(install_one(&dir, new, false).is_err());
        assert_eq!(fs::read_to_string(dir.join("SKILL.md")).unwrap(), "new\n");
        fs::remove_dir(temp(&dir.join("ux.md"))).unwrap();
        assert_eq!(install_one(&dir, next, false), Ok("updated".into()));
    }

    // AGENT-008
    #[cfg(unix)]
    #[test]
    fn a_linked_skill_is_never_written() {
        let tmp = tempfile::tempdir().unwrap();
        let (target, dir) = (tmp.path().join("mine"), tmp.path().join("flow-x"));
        fs::create_dir(&target).unwrap();
        std::os::unix::fs::symlink(&target, &dir).unwrap();
        for force in [false, true] {
            let what = install_one(&dir, &[("SKILL.md", "ours\n")], force).unwrap();
            assert!(what.starts_with(SKIPPED));
            assert_eq!(fs::read_dir(&target).unwrap().count(), 0);
        }
    }
}
