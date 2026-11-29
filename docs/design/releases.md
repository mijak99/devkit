# Releases
Specs: REL-001, REL-002, REL-003, REL-004, REL-005, REL-006, REL-008

How devkit works out what a system planned for a release, what it shipped, and how composite releases are shown.

## A release

`releases::release(workspace, system, version, milestone)` builds one release of one system:

- **Tag.** The system's `tag` pattern from `devkit.toml` with `{version}` filled in. If that tag does not exist yet, the release runs to `HEAD`.
- **Range.** It starts after the previous release: the highest tag under the same pattern whose version is lower, comparing versions part by part (split on `.` and `-`, numbers as numbers). Without one, it starts at the first commit.
- **Commits.** Each non-merge commit in the range that changes a file the system owns, outside every system's Backlog.md folder, counts. A commit touching only other systems or only Backlog.md files does not: devkit's own ticket commits carry a `Task:` trailer and would otherwise ship every ticket they edit.
- **Shipped and partly included.** A counting commit's references are resolved as for history ([commits.md](commits.md)). Every ticket it names gets the requirements the commit names plus, for commits naming a ticket, the requirements whose sections it changed. A ticket is shipped when it has its own system's last configured status (`Workspace::done_status`, which the relationship graph also uses), otherwise partly included. Status comes from the working tree, not from the tagged commit.
- **Planned.** The system's tickets whose `milestone` is the version or the tag, or names (by ID or title) a milestone item whose ID or title is. `--milestone` names the milestone instead, by ID or title.

`Release::groups` and `Release::diff` give the lists both the CLI and the web UI show. Release notes group shipped tickets by their first conventional-commit class label (`feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `build`, `ci`, `chore`, then `other`), in ticket number order, followed by the partly included tickets and then the counting commits that name no ticket. The diff lists planned tickets not shipped and shipped tickets not planned.

## Composite releases

A composite release is `releases/<name>.toml` in a system's folder, one `system = "version"` line per system. `release show` prints each line with the tag that version takes under that system's pattern; systems devkit does not know are shown as written. Nothing is checked between the listed versions; compatibility constraints are a later capability (REL-007).

## Output

`release notes`, `release diff` and `release show` print markdown-style text, or JSON with `--json` (`release-notes`, `release-diff`, `release` in `docs/schema/v1.json`).

## Where to look

- `crates/devkit-core/src/releases.rs`; `crates/devkit-cli/src/release.rs`; `crates/devkit-web/src/board.rs` (`release`)
- `crates/devkit-core/tests/releases.rs`; `crates/devkit-cli/tests/cli.rs` (`release_commands`)
