---
capability: Releases
code: REL
---
# Releases

Purpose: what a system intends to ship, what it shipped, and the difference.

## Requirements

### REL-001: Release tags
Status: approved
Each system's release tags SHALL follow the `tag` pattern declared for it in `devkit.toml` (e.g. `worker/v{version}`).

### REL-002: Planned content
Status: approved
A release's planned content SHALL be the system's tickets assigned to the milestone with the release's name: a milestone whose ID or title is the release's version or tag, or the milestone given with `--milestone`.

### REL-003: Shipped content
Status: approved
A release's commits SHALL be those between the previous release tag and the release tag (or `HEAD`) that change a file of the system outside every Backlog.md folder. Its shipped content SHALL be those commits, the done tickets their references name and the requirements covered. A ticket is done when it has its system's last configured status, as it reads when the release is shown.

#### Scenario: A ticket update ships nothing
- GIVEN a commit that changes only Backlog.md files and names `TASK-4`
- WHEN a release whose range holds it is shown
- THEN the commit is not among the release's commits
- AND it does not make `TASK-4` shipped or partly included

### REL-004: Release notes
Status: approved
`release notes <system> <version>` SHALL list the shipped tickets grouped by class label, with the requirements each one added or changed.

### REL-005: Planned versus shipped
Status: approved
`release diff <system> <version>` SHALL list planned tickets not shipped and shipped tickets not planned.

### REL-006: Composite releases
Status: approved
A system MAY define a release as a file `releases/<name>.toml` in its folder listing `system = "version"` pairs. `release show <system> <name>` SHALL display such a file and SHALL NOT validate compatibility between the listed versions.

### REL-007: Compatibility constraints
Status: future
A system SHALL be able to declare the versions of other systems it is compatible with, and composite releases SHALL be checked against those declarations.

### REL-008: Partly included tickets
Status: approved
A ticket that a release's commits name and that is not done SHALL be listed as partly included, apart from the shipped tickets, with the requirements covered, in the release notes. A ticket MAY be listed in more than one release.
