---
capability: Releases
code: REL
---
# Releases

Purpose: what a system has shipped and what is waiting to ship, recorded as git tags that no milestone affects.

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
A system MAY define a release as a file `releases/<name>.toml` in its folder listing `system = "version"` pairs. `release show <system> <name>` SHALL display such a file and SHALL NOT validate compatibility between the listed versions.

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
`release list <system>` SHALL list the system's releases, newest first, with their tags.

### REL-011: Creating a release
Status: approved
`release create <system> <version>` SHALL create an annotated tag on `HEAD` named by the system's pattern, whose message is the notes given or else the unreleased changes' generated notes, and SHALL change nothing else: no file, ticket or milestone is written, nothing is committed, and nothing is pushed. It SHALL print the command that pushes the tag.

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
