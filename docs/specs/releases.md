---
capability: Releases
code: REL
---
# Releases

Purpose: what a system has shipped and what is waiting to ship, recorded as git tags that no milestone affects, and the releases being planned before they are made.

## Requirements

### REL-001: Release tags
Status: approved
Each system's release tags SHALL follow the `tag` pattern declared for it in `devkit.toml` (e.g. `worker/v{version}`). A tag following the pattern SHALL be a release of the system however it was created.

### REL-003: Release contents
Status: approved
A release's commits SHALL be those between the previous release tag and the release tag that change a file of the system outside every Backlog.md folder. Its shipped content SHALL be those commits, the done tickets their references name and the requirements covered. A ticket is done when it has its system's last configured status, as it reads when the release is shown.

#### Scenario: A ticket update ships nothing
- GIVEN a commit that changes only Backlog.md files and names `TASK-4`
- WHEN a release whose range holds it is shown
- THEN the commit is not among the release's commits
- AND it does not make `TASK-4` shipped or partly included

### REL-004: Release notes
Status: approved
`release notes <system> [version]` SHALL list the shipped tickets grouped by class label, with the requirements each one added or changed.

### REL-006: Composite releases
Status: approved
A system MAY define a release as a file `releases/<name>.toml` in its folder listing `system = "version"` pairs. `release show <system> <name>` SHALL display such a file and SHALL NOT validate compatibility between the listed versions. `release list <system>` SHALL name the system's composite releases after its other releases.

### REL-007: Compatibility constraints
Status: future
A system SHALL be able to declare the versions of other systems it is compatible with, and composite releases SHALL be checked against those declarations.

### REL-008: Partly included tickets
Status: approved
A ticket that a release's commits name and that is not done SHALL be listed as partly included, apart from the shipped tickets, with the requirements covered, in the release notes. A ticket MAY be listed in more than one release.

### REL-009: Unreleased changes
Status: approved
The unreleased changes of a system SHALL be its commits, shipped tickets and partly included tickets since its latest release tag, or since its first commit when it has none, as a release without a version. `release notes <system>` without a version SHALL show them.

### REL-010: Listing releases
Status: approved
`release list <system>` SHALL list the system's planned releases (REL-015) that are not made yet, then its releases, newest first, with their tags, marking the planned ones.

### REL-011: Creating a release
Status: approved
`release create <system> <version>` SHALL create an annotated tag on `HEAD` named by the system's pattern, whose message is the notes given or else the unreleased changes' generated notes, and SHALL change nothing else but the tickets REL-019 names: no other file and no milestone is written, and nothing is pushed. It SHALL print the command that pushes the tag.

### REL-012: Refused releases
Status: approved
`release create` SHALL create nothing, and say why, when the version is not three dot-separated numbers without leading zeros, is not higher than the system's latest release, or names an existing tag; when there are no unreleased changes; or when the notes are empty. It SHALL warn, and still create the release, when files have uncommitted changes, which the release does not include.

#### Scenario: A lower version
- GIVEN a latest release `0.2.0` and unreleased changes
- WHEN `release create app 0.1.5` is run
- THEN no tag is created
- AND the message names `0.2.0` as the latest release

### REL-013: Suggested version
Status: approved
The unreleased changes SHALL come with a suggested version: the next major version when a commit is marked breaking (`!` after its type, or a `BREAKING CHANGE` trailer), but the next minor version while the latest release is 0.x; otherwise the next minor version when a commit is a `feat`; otherwise the next patch version; `0.1.0` when the system has no release. The suggestion SHALL NOT be applied without the person naming the version.

### REL-014: Saved notes
Status: approved
The notes of a release whose tag has a message SHALL be that message; a release without one SHALL have generated notes. The generated notes SHALL stay available beside a saved message.

### REL-015: Planned releases
Status: approved
`release plan <system> <version>` SHALL create the plan of a release that is not made yet: the file `backlog/releases/<version>.md` of the system, holding the version, an optional title (the goal) and the draft release notes as its text. On an existing plan it SHALL change the title and notes given. `--rename <version>` SHALL change the plan's version, and the `release` of every active or completed ticket planned in it with it. A file in that folder is a plan when its frontmatter has a `version` in that form. A plan SHALL be refused, and nothing written, for a version that is not three dot-separated numbers without leading zeros, that has a tag, or that another plan has; and a plan whose tag exists SHALL be fixed, as a record of what was planned. A release is planned until its tag exists; no status is stored.

#### Scenario: Renaming a plan
- GIVEN a plan `1.1.0` and two tickets planned in it
- WHEN it is renamed to `1.3.0`
- THEN the file is `1.3.0.md` and both tickets name `1.3.0`

### REL-016: Planning tickets into a release
Status: approved
A ticket SHALL be put in a planned release with `task edit --release <version>`, which writes its `release` frontmatter key (and `task create --release`); `--release ""` removes it. A ticket SHALL be in at most one release. The edit SHALL be refused, naming the reason, when no plan has that version or when its tag exists. `task` SHALL show the ticket's release, and its JSON `release`. The key is independent of the ticket's `milestone`.

### REL-017: Reviewing a plan
Status: approved
`release notes <system> <version>` of a planned version SHALL show the plan against what has happened: the planned tickets that are done (ready) and those that are not, the tickets that commits since the latest release name and that are in no release (not planned), the ready tickets that no commit since the latest release names, the draft notes, and a warning when the version is not higher than the latest release or when there are no unreleased changes.

#### Scenario: A commit for a ticket nobody planned
- GIVEN a plan `1.1.0`, a ticket `TASK-3` in no release and a commit since the latest release naming it
- WHEN `release notes app 1.1.0` is run
- THEN `TASK-3` is listed as not planned

### REL-018: Plan output
Status: approved
`release plan` and `release notes` of a planned version SHALL print the plan's review, or with `--json` the `release-plan` envelope; `release list --json` SHALL mark each release as planned or not.

### REL-019: Releasing a plan
Status: approved
`release create <system> <version>` of a planned version SHALL use the plan's draft notes as the tag message when no notes are given and the plan has some, else the generated notes, and SHALL be allowed without a plan (REL-011, REL-012). After the tag exists, the tickets planned in the version that are not done SHALL lose their `release`, and done tickets SHALL keep it. With or without a plan, the release's shipped tickets (REL-003) that are active or completed tickets of the system and in no release SHALL get `release: <version>`; a ticket that names another release SHALL keep that. These edits SHALL be one commit when the system's `auto_commit` is on. The tag SHALL be created first, so the tagged commit does not change, and a failure to update the tickets SHALL be a warning, not a refusal. The output SHALL name the tickets that lost their release and those that got it.

#### Scenario: An unfinished ticket
- GIVEN a plan `1.3.0` with a done ticket and an unfinished one
- WHEN `release create app 1.3.0` is run
- THEN the tag `v1.3.0` exists with the draft notes, the unfinished ticket has no `release` and the done one still names `1.3.0`

#### Scenario: A shipped ticket nobody planned
- GIVEN a done ticket `TASK-3` in no release and a commit since the latest release naming it
- WHEN `release create app 1.3.0` is run
- THEN `TASK-3` has `release: 1.3.0`

### REL-021: Version offered for a plan
Status: approved
A form that plans a release SHALL offer a version, which the person can change: the suggested one (REL-013), or the next minor version after the latest release when there are no unreleased changes (`0.1.0` without a release). When a planned release has that version or a higher one, it SHALL be the next minor version after the highest planned one.

#### Scenario: A plan has the suggested version
- GIVEN the latest release `0.3.0`, unreleased features and a planned release `0.4.0`
- WHEN a release is to be planned
- THEN `0.5.0` is offered

### REL-020: Promoting a milestone
Status: approved
`release plan <system> <version> --from-milestone <milestone>` SHALL create the plan of `<version>` from an active milestone (by ID or title): the milestone's title as the plan's goal, its description as the draft notes (nothing when it is only the line devkit writes), and `release: <version>` on its active and completed tickets that have no release. It SHALL be refused, and write nothing, when a ticket is planned in a release that is not made, naming the tickets, or when the plan exists. Tickets that name a made release SHALL be left alone. The milestone and its tickets' `milestone` SHALL be unchanged and nothing SHALL link the plan to the milestone afterwards.

#### Scenario: A ticket already planned elsewhere
- GIVEN milestone `m-1` with `TASK-3`, which is planned in `1.2.0`
- WHEN `release plan app 1.3.0 --from-milestone m-1` is run
- THEN it is refused naming `TASK-3 (1.2.0)` and no file changes
