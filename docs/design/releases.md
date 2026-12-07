# Releases
Specs: REL-001, REL-003, REL-004, REL-006, REL-008, REL-009, REL-010, REL-011, REL-012, REL-013, REL-014
ADR: 0025

How devkit works out what a system has shipped and is about to ship, and creates releases. A release is a git tag; milestones play no part ([ADR 0025](../adr/0025-releases-are-tags-independent-of-milestones.md)).

## A release

`releases::release(workspace, system, version)` builds one release of one system. `version` is a tagged version, or `None` for the unreleased changes.

- **Tag.** The system's `tag` pattern from `devkit.toml` with `{version}` filled in. A version whose tag does not exist is an error. Without a version there is no tag and the range ends at `HEAD`.
- **Range.** It starts after the previous release: for a tagged version, the highest tag under the pattern whose version is lower; for the unreleased changes, the highest tag. Versions compare by semver precedence: numbers part by part, a pre-release suffix below the bare version. Without a previous release it starts at the first commit.
- **Commits.** Each non-merge commit in the range that changes a file the system owns, outside every system's Backlog.md folder, counts. A commit touching only other systems or only Backlog.md files does not: devkit's own ticket commits carry a `Task:` trailer and would otherwise ship every ticket they edit.
- **Shipped and partly included.** A counting commit's references are resolved as for history ([commits.md](commits.md)). Every ticket it names gets the requirements the commit names plus, for commits naming a ticket, the requirements whose sections it changed. A ticket is shipped when it has its own system's last configured status (`Workspace::done_status`, which the relationship graph also uses), otherwise partly included. Status comes from the working tree, not from the tagged commit.

`Release::groups` gives the lists the CLI and the web UI show. Release notes group shipped tickets by their first conventional-commit class label (`feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `build`, `ci`, `chore`, then `other`), in ticket number order, followed by the partly included tickets and then the counting commits that name no ticket.

## Notes

`Release::notes(workspace)` renders those lists as Markdown, the text a new tag gets as its message. `releases::message(workspace, system, version)` reads the message of an existing tag: its text when the tag is annotated, nothing for a lightweight tag (whose "message" git reports is the tagged commit's). `release notes` prints the saved message when there is one and the generated notes otherwise, `--generated` forces the latter; the JSON carries both.

## Suggested version

`releases::suggest(workspace, release)` reads the unreleased commits' subjects and bodies: a `!` before the colon of the conventional-commit subject, or a `BREAKING CHANGE` trailer, is breaking; `feat` is a feature. The result is the next major, minor or patch of the latest release (REL-013); `0.1.0` without one. It is advice only.

## Creating a release

`releases::create(workspace, system, version, notes)` checks REL-012 in this order (version form, tag unused, higher than the latest, unreleased commits, notes not empty), then runs `git tag -a <tag> -F -` on `HEAD` with the notes on standard input. Uncommitted changes (`git status --porcelain`) are returned as a warning. It returns the tag, the commit and the warnings. It writes no file, makes no commit and never contacts a remote; the caller prints `git push <remote> <tag>`. The version must be `MAJOR.MINOR.PATCH` numbers without leading zeros; pre-release suffixes are not accepted for new releases, though hand-made tags carrying one are ordered below the version without it (semver precedence), and a tag whose version has no numbers ranks below every real release.

## Composite releases

A composite release is `releases/<name>.toml` in a system's folder, one `system = "version"` line per system. `release show` prints each line with the tag that version takes under that system's pattern; systems devkit does not know are shown as written. Nothing is checked between the listed versions; compatibility constraints are a later capability (REL-007).

## Output

`release list`, `release notes`, `release create` and `release show` print markdown-style text, or JSON with `--json` (`release-list`, `release-notes`, `release-created`, `release` in `docs/schema/v1.json`). The unreleased changes have `version` and `tag` null and a `suggested_version`.

## Where to look

- `crates/devkit-core/src/releases.rs`; `crates/devkit-cli/src/release.rs`; `crates/devkit-web/src/board.rs` (`release`)
- `crates/devkit-core/tests/releases.rs`; `crates/devkit-cli/tests/cli.rs` (`release_commands`)
