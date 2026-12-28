//! The git queries devkit needs, through the `git` command, and the
//! references a commit message carries.

use std::collections::{BTreeSet, HashMap};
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
    Ok(String::from_utf8_lossy(&bytes_with_input(dir, args, input)?).into_owned())
}

/// As `git_with_input`, with the output as git wrote it.
fn bytes_with_input(dir: &Path, args: &[&str], input: &str) -> Result<Vec<u8>, String> {
    use std::io::Write;
    use std::process::Stdio;
    let failed = |e: std::io::Error| format!("cannot run git: {e}");
    let mut child = Command::new("git")
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(failed)?;
    let mut stdin = child.stdin.take().expect("stdin is piped");
    // Written beside the reading: git answers before it has read everything,
    // and both sides would wait once the pipes are full.
    let (written, out) = std::thread::scope(|s| {
        let writer = s.spawn(move || stdin.write_all(input.as_bytes()));
        let out = child.wait_with_output();
        (writer.join().expect("the writer does not panic"), out)
    });
    let out = out.map_err(failed)?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    written.map_err(failed)?;
    Ok(out.stdout)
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

/// What a commit did to a file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileChange {
    /// The new-side line ranges (1-based start, count) that changed; a count
    /// of 0 is a deletion after line `start`.
    pub lines: Vec<(usize, usize)>,
    /// The file as committed.
    pub text: String,
}

/// What each non-merge commit did to each file in `wanted` (a commit's full
/// hash and a path relative to `dir`), by hash and path. A file the commit
/// deleted or did not change is left out, and so is one git cannot read, such
/// as an object a partial clone cannot fetch.
pub fn file_changes(
    dir: &Path,
    wanted: &BTreeSet<(&str, &str)>,
) -> HashMap<(String, String), FileChange> {
    read_changes(dir, wanted).unwrap_or_else(|_| {
        // One unreadable object fails them all: ask for each by itself.
        let each = wanted.iter().map(|w| BTreeSet::from([*w]));
        each.filter_map(|w| read_changes(dir, &w).ok())
            .flatten()
            .collect()
    })
}

/// `file_changes` with one `git diff-tree` per hundred files and one `git
/// cat-file`, however many commits there are; fails when git cannot read
/// any one of them.
fn read_changes(
    dir: &Path,
    wanted: &BTreeSet<(&str, &str)>,
) -> Result<HashMap<(String, String), FileChange>, String> {
    let hashes: BTreeSet<&str> = wanted.iter().map(|(h, _)| *h).collect();
    let input: String = hashes.iter().map(|h| format!("{h}\n")).collect();
    let files: BTreeSet<&str> = wanted.iter().map(|(_, p)| *p).collect();
    let files: Vec<&str> = files.into_iter().collect();
    let mut hunks = Vec::new();
    // A command line has a length limit.
    for files in files.chunks(100) {
        let mut args = vec!["-c", "core.quotePath=false", "--literal-pathspecs"];
        args.extend(["diff-tree", "--stdin", "--root", "-r", "-p", "--unified=0"]);
        args.extend(["--full-index", "--no-renames", "--no-color", "--relative"]);
        args.push("--");
        args.extend(files);
        let diff = git_with_input(dir, &args, &input)?;
        let found = changed_lines(&diff, &hashes).into_iter();
        hunks.extend(found.filter(|c| wanted.contains(&(c.hash.as_str(), c.path.as_str()))));
    }
    if hunks.is_empty() {
        return Ok(HashMap::new());
    }

    let input: String = hunks.iter().map(|c| format!("{}\n", c.blob)).collect();
    let blobs = bytes_with_input(dir, &["cat-file", "--batch"], &input)?;
    let mut rest = blobs.as_slice();
    let mut out = HashMap::new();
    for c in hunks {
        // `<hash> blob <size>`, the content and a line feed.
        let blob = rest.iter().position(|b| *b == b'\n').and_then(|end| {
            let head = std::str::from_utf8(&rest[..end]).ok()?;
            let size: usize = head.rsplit_once(" blob ")?.1.parse().ok()?;
            let text = rest.get(end + 1..end + 1 + size)?;
            Some((text, rest.get(end + 2 + size..)?))
        });
        let (text, after) = blob.ok_or_else(|| format!("git cannot read {}", c.path))?;
        rest = after;
        let text = String::from_utf8_lossy(text).into_owned();
        let lines = c.lines;
        out.insert((c.hash, c.path), FileChange { lines, text });
    }
    Ok(out)
}

/// The hunks of one file in one commit.
#[derive(Debug, PartialEq, Eq)]
struct Hunks {
    hash: String,
    path: String,
    /// The object holding the file as committed.
    blob: String,
    lines: Vec<(usize, usize)>,
}

/// The new-side line ranges in the output of `git diff-tree --stdin -p
/// --unified=0 --full-index`; deleted files are left out.
fn changed_lines(diff: &str, hashes: &BTreeSet<&str>) -> Vec<Hunks> {
    let range = |r: &str| -> Option<(usize, usize)> {
        let (start, count) = r.split_once(',').unwrap_or((r, "1"));
        Some((start.parse().ok()?, count.parse().ok()?))
    };
    let mut out: Vec<Hunks> = Vec::new();
    let (mut hash, mut blob, mut kept) = ("", "", false);
    let mut lines = diff.split('\n');
    while let Some(l) = lines.next() {
        if hashes.contains(l) {
            hash = l;
        } else if let Some(i) = l.strip_prefix("index ") {
            let new = i.split_once("..").map_or("", |(_, new)| new);
            blob = new.split(' ').next().unwrap_or("");
        } else if let Some(name) = l.strip_prefix("+++ ") {
            let name = unquoted(name);
            let path = name.strip_prefix("b/");
            kept = path.is_some();
            out.extend(path.map(|p| Hunks {
                hash: hash.to_string(),
                path: p.to_string(),
                blob: blob.to_string(),
                lines: Vec::new(),
            }));
        } else if let Some(hunk) = l.strip_prefix("@@ -") {
            let mut ranges = hunk.split(' ');
            let old = ranges.next().and_then(range);
            let new = ranges.next().and_then(|r| range(r.strip_prefix('+')?));
            let (Some(old), Some(new)) = (old, new) else {
                continue;
            };
            if let Some(c) = out.last_mut().filter(|_| kept) {
                c.lines.push(new);
            }
            // The changed lines themselves can look like any of the above.
            let mut left = old.1 + new.1;
            while left > 0 {
                match lines.next() {
                    Some(l) if l.starts_with('\\') => {}
                    Some(_) => left -= 1,
                    None => break,
                }
            }
        }
    }
    out
}

/// A file name in a diff header as it is: git puts one holding a quote, a
/// backslash or a control character in quotes, C style, and ends another one
/// holding a space with a tab.
fn unquoted(name: &str) -> String {
    let quoted = name.strip_prefix('"').and_then(|n| n.strip_suffix('"'));
    let Some(quoted) = quoted else {
        return name.trim_end_matches('\t').to_string();
    };
    let mut out = String::new();
    let mut chars = quoted.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        out.push(match chars.next().unwrap_or('\\') {
            'a' => '\x07',
            'b' => '\x08',
            't' => '\t',
            'n' => '\n',
            'v' => '\x0b',
            'f' => '\x0c',
            'r' => '\r',
            // Three octal digits: a control character, as quotePath is off.
            d @ '0'..='7' => {
                let digits = [Some(d), chars.next(), chars.next()];
                let value = digits.iter().flatten().filter_map(|d| d.to_digit(8));
                char::from_u32(value.fold(0, |n, d| n * 8 + d)).unwrap_or('?')
            }
            other => other,
        });
    }
    out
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

    // GIT-005: Windows has no files with such names, so only the parsing is tested.
    #[test]
    fn hunks_of_a_file_with_a_quoted_name() {
        let hash = "a".repeat(40);
        let diff = format!(
            "{hash}\ndiff --git \"a/x \\\"2\\\".md\" \"b/x \\\"2\\\".md\"\nindex 00..11 100644\n--- \"a/x \\\"2\\\".md\"\n+++ \"b/x \\\"2\\\".md\"\n@@ -1 +1,2 @@\n-a\n+b\n+c\n@@ -9,2 +10,0 @@\n-d\n-e\ndiff --git a/y.md b/y.md\ndeleted file mode 100644\nindex 22..00\n--- a/y.md\n+++ /dev/null\n@@ -1 +0,0 @@\n-z\n"
        );
        let found = changed_lines(&diff, &BTreeSet::from([hash.as_str()]));
        assert_eq!(
            found,
            [Hunks {
                hash: hash.clone(),
                path: "x \"2\".md".into(),
                blob: "11".into(),
                lines: vec![(1, 2), (10, 0)],
            }]
        );
        assert_eq!(unquoted(r#""b/a\\b\tc\001d""#), "b/a\\b\tc\x01d");
        assert_eq!(unquoted("b/a b.md\t"), "b/a b.md");
    }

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
