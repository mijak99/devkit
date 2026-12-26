//! The git queries devkit needs, through the `git` command, and the
//! references a commit message carries.

use std::path::{Path, PathBuf};
use std::process::Command;

/// A commit with its message and the files it changed, relative to the
/// directory git was asked from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    pub hash: String,
    pub message: String,
    pub files: Vec<String>,
}

/// Runs git in `dir`; `Err` holds git's message, or why git could not run.
pub fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    run(Command::new("git").args(args).current_dir(dir))
}

fn run(cmd: &mut Command) -> Result<String, String> {
    let out = cmd.output().map_err(|e| format!("cannot run git: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// As `git`, with `input` on standard input.
pub fn git_with_input(dir: &Path, args: &[&str], input: &str) -> Result<String, String> {
    use std::io::Write;
    use std::process::Stdio;
    let mut child = Command::new("git")
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(input.as_bytes())
            .map_err(|e| format!("cannot run git: {e}"))?;
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

pub fn is_repository(dir: &Path) -> bool {
    git(dir, &["rev-parse", "--is-inside-work-tree"]).is_ok_and(|s| s.trim() == "true")
}

/// Commits `paths` (relative to `dir`, created, changed or deleted) with
/// `message`, leaving anything else staged or modified alone. A path that is
/// neither in the working tree nor known to git (a deleted file that was never
/// committed) is left out. `Ok(false)` when `dir` is not in a repository or
/// nothing is left to commit.
pub fn commit_paths(
    dir: &Path,
    paths: &[String],
    message: &str,
    no_verify: bool,
) -> Result<bool, String> {
    if !is_repository(dir) {
        return Ok(false);
    }
    let known: Vec<&str> = paths
        .iter()
        .map(String::as_str)
        .filter(|p| {
            dir.join(p).exists()
                || git(dir, &["ls-files", "--", p]).is_ok_and(|o| !o.trim().is_empty())
        })
        .collect();
    if known.is_empty() {
        return Ok(false);
    }
    let mut add = vec!["add", "-A", "--"];
    add.extend(&known);
    git(dir, &add)?;
    let mut commit = vec!["commit", "-q", "-m", message];
    if no_verify {
        commit.push("--no-verify");
    }
    commit.push("--");
    commit.extend(&known);
    git(dir, &commit)?;
    Ok(true)
}

/// The staged files, relative to `dir`.
pub fn staged_files(dir: &Path) -> Result<Vec<String>, String> {
    let args = ["diff", "--cached", "--name-only", "--relative", "-z"];
    Ok(paths(&git(dir, &args)?))
}

/// The paths in git's `-z` output, which holds them raw: otherwise git quotes
/// and escapes non-ASCII names.
fn paths(out: &str) -> Vec<String> {
    out.split('\0')
        .map(|f| f.trim_start_matches('\n'))
        .filter(|f| !f.is_empty())
        .map(String::from)
        .collect()
}

/// Non-merge commits after `rev` up to `HEAD`, oldest first.
pub fn commits_since(dir: &Path, rev: &str) -> Result<Vec<Commit>, String> {
    // git would read it as an option.
    if rev.starts_with('-') {
        return Err(format!("`{rev}` is not a revision"));
    }
    log(dir, &format!("{rev}..HEAD"))
}

/// Every non-merge commit reachable from `HEAD`, oldest first; none in a
/// repository without commits.
pub fn history(dir: &Path) -> Result<Vec<Commit>, String> {
    if git(dir, &["rev-parse", "--verify", "--quiet", "HEAD"]).is_err() {
        return Ok(Vec::new());
    }
    log(dir, "HEAD")
}

/// The new-side line ranges (1-based start, count) that commit `hash`
/// changed in `path`; a count of 0 is a deletion after line `start`.
pub fn changed_lines(dir: &Path, hash: &str, path: &str) -> Result<Vec<(usize, usize)>, String> {
    let out = git(
        dir,
        &[
            "show",
            "--format=",
            "--unified=0",
            "--no-color",
            hash,
            "--",
            path,
        ],
    )?;
    Ok(out
        .lines()
        .filter_map(|l| {
            let new = l
                .strip_prefix("@@ ")?
                .split(' ')
                .nth(1)?
                .strip_prefix('+')?;
            let (start, count) = new.split_once(',').unwrap_or((new, "1"));
            Some((start.parse().ok()?, count.parse().ok()?))
        })
        .collect())
}

/// Non-merge commits in `range` (anything `git log` takes), oldest first,
/// with the files they changed.
pub fn log(dir: &Path, range: &str) -> Result<Vec<Commit>, String> {
    let out = git(
        dir,
        &[
            "log",
            "--reverse",
            "--no-merges",
            "--relative",
            "--name-only",
            "-z",
            "--format=%x1e%H%x1f%B%x1f",
            range,
        ],
    )?;
    Ok(out
        .split('\x1e')
        .filter_map(|rec| {
            let mut parts = rec.splitn(3, '\x1f');
            let hash = parts.next()?.trim().to_string();
            let message = parts.next()?.trim().to_string();
            let files = paths(parts.next().unwrap_or(""));
            (!hash.is_empty()).then_some(Commit {
                hash,
                message,
                files,
            })
        })
        .collect())
}

/// The commits that changed `path` (relative to `dir`), oldest first, with
/// their messages, after `since` when given; no files are listed.
pub fn file_history(dir: &Path, path: &str, since: Option<&str>) -> Result<Vec<Commit>, String> {
    let range = since.map(|s| format!("{s}..HEAD"));
    let mut args = vec!["log", "--reverse", "--format=%x1e%H%x1f%B"];
    args.extend(range.as_deref());
    args.extend(["--", path]);
    let out = git(dir, &args)?;
    Ok(out
        .split('\x1e')
        .filter_map(|rec| {
            let (hash, message) = rec.split_once('\x1f')?;
            Some(Commit {
                hash: hash.trim().to_string(),
                message: message.trim().to_string(),
                files: Vec::new(),
            })
        })
        .collect())
}

/// `path` (relative to `dir`) as committed in `hash`.
pub fn show(dir: &Path, hash: &str, path: &str) -> Result<String, String> {
    git(dir, &["show", &format!("{hash}:./{path}")])
}

/// The Markdown files directly in `folders` (relative to `dir`, as returned)
/// that any commit on a local or remote-tracking branch added, deleted ones
/// included (IDS-001). Never fetches. None outside a repository; inside one,
/// every failure of git is an error.
// ponytail: walks the whole history on each call; cache per branch tip if that gets slow.
pub fn added_files(dir: &Path, folders: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    // Not `is_repository`: that is also false when git refuses the repository
    // or cannot run, which would hide the other branches' numbers.
    let real = dir
        .canonicalize()
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    if !real.ancestors().any(|a| a.join(".git").exists()) {
        return Ok(Vec::new());
    }
    let mut cmd = Command::new("git");
    cmd.current_dir(dir)
        // A partial clone would otherwise download missing objects. Git before
        // 2.45 knows only the second: no protocol is allowed.
        .env("GIT_NO_LAZY_FETCH", "1")
        .env("GIT_ALLOW_PROTOCOL", "")
        .args(["-c", "log.showRoot=true", "--literal-pathspecs", "log"])
        .args(["--branches", "--remotes"])
        // --full-history: a side branch whose files are gone after the merge.
        // -c: a file added while resolving a merge.
        .args(["--full-history", "-c", "--no-renames", "--diff-filter=A"])
        .args(["--no-show-signature", "--format=", "--name-only", "-z"])
        .args(["--relative", "--"])
        .args(folders);
    Ok(paths(&run(&mut cmd)?)
        .into_iter()
        .map(PathBuf::from)
        .filter(|f| f.extension().is_some_and(|e| e == "md"))
        // The root folder is `.` in a location and empty in git's output.
        .filter(|f| {
            folders
                .iter()
                .any(|d| f.parent() == Some(d.strip_prefix(".").unwrap_or(d)))
        })
        .collect())
}

/// The references in a commit message (GIT-001, GIT-004): each `Task:`,
/// `Req:` and `ADR:` line's comma-separated references, with the key, and
/// each `[REF]` in the subject, with an empty key. Keys match regardless of
/// case and are returned as `Task`, `Req` or `ADR`.
pub fn message_refs(message: &str) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    let mut lines = message.lines();
    if let Some(subject) = lines.next() {
        let mut rest = subject;
        while let Some(open) = rest.find('[') {
            let Some(close) = rest[open..].find(']') else {
                break;
            };
            let r = rest[open + 1..open + close].trim();
            if !r.is_empty() && !r.contains(char::is_whitespace) {
                out.push(("", r.to_string()));
            }
            rest = &rest[open + close + 1..];
        }
    }
    for line in lines {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let key = match key.trim().to_ascii_lowercase().as_str() {
            "task" => "Task",
            "req" => "Req",
            "adr" => "ADR",
            _ => continue,
        };
        for r in value.split(',').map(str::trim).filter(|r| !r.is_empty()) {
            out.push((key, r.to_string()));
        }
    }
    out
}

/// Whether a commit message carries a `Migration:` trailer (MIGR-004).
pub fn is_migration(message: &str) -> bool {
    message.lines().skip(1).any(|l| {
        l.split_once(':')
            .is_some_and(|(k, _)| k.trim().eq_ignore_ascii_case("migration"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // GIT-001, GIT-004
    #[test]
    fn refs_from_trailers_and_subject() {
        let m = "feat(x): thing [TASK-5] [AUTH-001]\n\nBody text: not a trailer.\n\nTask: TASK-5, worker:TASK-2\nreq: AUTH-002\nADR: 0003";
        assert_eq!(
            message_refs(m),
            [
                ("", "TASK-5".to_string()),
                ("", "AUTH-001".into()),
                ("Task", "TASK-5".into()),
                ("Task", "worker:TASK-2".into()),
                ("Req", "AUTH-002".into()),
                ("ADR", "0003".into()),
            ]
        );
        assert!(is_migration("chore: migrate\n\nMigration: 0002-relations"));
        assert!(!is_migration("Migration: in the subject only"));
    }
}
