# Releases
Specs: REL-001, REL-003, REL-004, REL-006, REL-008, REL-009, REL-010, REL-011, REL-012, REL-013, REL-014, REL-015, REL-016, REL-017, REL-018, REL-019, REL-020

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

`releases::suggest(workspace, release)` reads the unreleased commits' subjects and bodies: a `!` before the colon of the conventional-commit subject, or a `BREAKING CHANGE` trailer, is breaking; `feat` is a feature. The result is the next major, minor or patch of the latest release (REL-013); `0.1.0` without one. It is advice only. `releases::suggested(workspace, system)` gives the same version without working out the tickets and requirements of the unreleased commits, which costs git calls per commit; views that need only the version, such as planning, use it.

## Creating a release

`releases::create(workspace, system, version, notes)` checks REL-012 in this order (version form, tag unused, higher than the latest, unreleased commits, notes not empty), then runs `git tag -a <tag> -F -` on `HEAD` with the notes on standard input. Uncommitted changes (`git status --porcelain`) are returned as a warning. It returns the tag, the commit and the warnings. It writes no file, makes no commit and never contacts a remote; the caller prints `git push <remote> <tag>`. The version must be `MAJOR.MINOR.PATCH` numbers without leading zeros; pre-release suffixes are not accepted for new releases, though hand-made tags carrying one are ordered below the version without it (semver precedence), and a tag whose version has no numbers ranks below every real release.

## Composite releases

A composite release is `releases/<name>.toml` in a system's folder, one `system = "version"` line per system. `release show` prints each line with the tag that version takes under that system's pattern; systems devkit does not know are shown as written. `releases::composites` names a system's files, for `release list` and the web's release page (WEB-020). Nothing is checked between the listed versions; compatibility constraints are a later capability (REL-007).

## Output

`release list`, `release plan`, `release notes`, `release create` and `release show` print markdown-style text, or JSON with `--json` (`release-list`, `release-plan`, `release-notes`, `release-created`, `release` in `docs/schema/v1.json`). `release notes` of a version that is planned and not tagged is a plan review (`release-plan`). The unreleased changes have `version` and `tag` null and a `suggested_version`.

## Planned releases

`plans.rs` reads and writes the plans of [ADR 0026](../adr/0026-planned-releases.md). They are read straight from `backlog/releases/*.md` of the system, not as workspace items: a plan has no item page and is not searched or checked, and the web refresh does not watch the folder (the web ticket adds that).

- **A plan.** `Plan` is a file whose frontmatter has a `version` in the form REL-012 gives (other files in the folder are ignored), its `title` and the text as the draft notes, with its `tag` under the system's pattern and `tagged`, whether that tag exists. Plans are listed newest version first. The version is edited with `PlanEdit.rename`, which also rewrites the tickets that name it (active and completed ones; archived tickets keep the old version); once `tagged` the plan is fixed. An edit that changes nothing writes nothing.
- **Edits.** `plans::edit` returns file changes (`PlanChange`), `plans::save` writes them as one operation and commits them as ticket changes are, with a `Task:` trailer for each ticket whose file changed (a rename), through `tickets::save_many`.
- **Tickets.** A ticket's `release` frontmatter key is read into `TicketFields.release` and written by `TicketEdit.release`. `tickets::edit` and `create` refuse a version without a plan or with a tag; `edit_unchecked` is for the edits that rename or release a plan. `plans::tickets` are the active and completed tickets naming a version.
- **Review.** `plans::review` takes the planned tickets (ready when done, as `Workspace::done_status` says, else unfinished), the tickets that the unreleased changes name (`Release::shipped` and `partial`) and that name no release, and the ready tickets no unreleased commit names. The warnings are the version not being above the latest tag and there being no unreleased changes.
- **Promoting.** `plans::promote` builds the plan as `edit` would (version and tag checks included) with the milestone's title as the goal and its description as the draft notes ([ADR 0027](../adr/0027-a-promoted-milestone-gives-its-title-as-the-goal.md)), and adds an edit of each of the milestone's active and completed tickets that name no release. A ticket in a planned release that is not made refuses the whole promotion, naming the tickets; one naming a release that is made, or that has no plan, is skipped. The milestone file is not touched.
- **Releasing.** `releases::create` takes the notes given, else the plan's, else the generated ones. After `git tag` it calls `plans::settle` with the shipped tickets of the unreleased changes it has already read. That removes `release` from the planned tickets that are not done, sets it on the shipped tickets that have none ([ADR 0028](../adr/0028-a-release-claims-the-unplanned-tickets-it-ships.md)) and saves both as one commit; a failure is a warning in `Created.warnings`, and `Created.cleared` and `Created.added` list the tickets.

## Where to look

- `crates/devkit-core/src/releases.rs`, `crates/devkit-core/src/plans.rs`; `crates/devkit-cli/src/release.rs`; `crates/devkit-web/src/board.rs` (`release`)
- `crates/devkit-core/tests/releases.rs`, `crates/devkit-core/tests/plans.rs`; `crates/devkit-cli/tests/cli.rs` (`release_commands`)
