# Check
Specs: CHECK-001, CHECK-002, CHECK-003, CHECK-004, CHECK-005, CHECK-006, CHECK-007, CHECK-008, CHECK-009, CHECK-010, CHECK-011, GIT-002

How `devkit check` turns flow's rules and the relation graph into findings.

## Findings

`core::check::check(workspace, options)` runs one function per rule over an opened workspace and returns findings sorted by path, line and rule. A finding carries the rule (a CHECK requirement ID, or `read` for a file that cannot be read as the item its location implies), a severity, a path relative to the root (or `commit <hash>`), a 1-based line (0 for a whole file or a commit) and a message saying what to do.

| Rule | Severity | Source |
|---|---|---|
| `read` | error | the workspace's problems: no `id`, bad YAML, unknown `relations:` type |
| CHECK-002 | error | relations declared in files with an `End::Missing` end, at the declaring line |
| CHECK-003 | error | a second item with the same system, kind and ID (case-insensitive), naming the first; there is deliberately no hidden identifier ([ADR 0010](../adr/0010-duplicates-detected-from-files.md)) |
| CHECK-004 | error | git history of each ADR |
| CHECK-005 | error | `supersedes` relations against each ADR's `Status:` line, both ways |
| CHECK-006 | warning | lines of spec and design files |
| CHECK-007 | warning | approved requirements with no incoming `verifies` |
| CHECK-008 | error | commits after `--since` |
| CHECK-009 | error | tickets in `Review` or `Done`, archived ones excepted |
| CHECK-010 | error | every item file against each migration's recogniser ([migrations.md](migrations.md)) |
| CHECK-011 | error | requirements with another status or none |

`devkit check` prints `path:line: severity rule: message` lines and a count, or the `check` kind of `docs/schema/v1.json` with `--json`, and exits 1 when any error was found. Scoped to a system (SYS-005), it keeps the findings in that system's files and about commits.

## Git

Git is reached through the `git` command (`core::git`), run in the repository root. Outside a repository CHECK-004 is skipped with a warning.

**CHECK-004.** For each ADR, the versions are: the file at `adr_baseline` if one is configured, each commit changing it after that (`git log --reverse -- path`, contents by `git show`), and the working tree when it differs from the last commit. From the first version reading `Status: Accepted`, each next version must equal the previous one apart from its `Status:` line, which must then read `Superseded by NNNN`, unless the commit carries a `Migration:` trailer. Every version is compared with CRLF read as LF, because Git checks files out with CRLF under `core.autocrlf`.

**CHECK-008.** `git log <since>..HEAD --no-merges --name-only` lists each commit with its changed files, and `commits::references` resolves its message as the commit-msg hook does ([commits.md](commits.md)). Each reference's problem is an error, and so is a commit naming no ticket through a `Task:` trailer or a subject item.

## Prose

CHECK-006 reads each spec and design file, skipping fenced code blocks and inline code spans, and looks for each word of `end_state_words` as whole words regardless of case, and for each system's ticket prefix followed by a number (`TASK-12`). One warning per line lists everything found on it.

## Configuration

```toml
[check]
end_state_words = ["previously", "no longer"]   # default: CHECK-006's list
adr_baseline = "44f5081"                         # ADR history counts from this commit
```

## Where to look

- `crates/devkit-core/src/check.rs`, `git.rs`; `crates/devkit-cli/src/maintain.rs` (`check`)
- `crates/devkit-core/tests/check.rs` (a passing and a failing fixture per rule), `crates/devkit-cli/tests/cli.rs`
