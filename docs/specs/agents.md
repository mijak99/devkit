---
capability: Agent guidance
code: AGENT
---
# Agent guidance

Purpose: agents learn how to use devkit from devkit itself, in the version they are running.

## Requirements

### AGENT-001: Skills
Status: approved
devkit SHALL provide a usage skill `devkit`, describing the commands, output formats, reference syntax, commit trailers and `check`, and the workflow skills `flow-triage`, `flow-spec`, `flow-design`, `flow-adr`, `flow-deliver` and `flow-review`. The skills SHALL need no tool other than devkit and git to manage tickets, and SHALL NOT depend on features of one agent harness.

### AGENT-002: Versioned with the binary
Status: approved
The binary SHALL contain the skills it installs, so installing needs no network access and gives the skills of that version.

### AGENT-003: Instructions command
Status: approved
`instructions [topic]` SHALL print the usage guide, generated from the same source as the `devkit` skill, for agents without the skills.

### AGENT-004: Init writes agent pointers
Status: approved
`init` SHALL write or update a marked block in `AGENTS.md` and `CLAUDE.md` that tells agents to work by the flow skills and read single `devkit instructions` topics for what these do not cover, or, without the skills, to run `devkit instructions` first. Content outside the block SHALL be left unchanged.

#### Scenario: Existing CLAUDE.md
- GIVEN a CLAUDE.md with project rules and no devkit block
- WHEN `init` runs twice
- THEN the file holds the project rules unchanged and exactly one devkit block

### AGENT-005: Init writes a default config
Status: approved
`init` SHALL write a `devkit.toml` in the repository root when none exists, declaring the binary's schema, the `flow@1` profile and one system named after the folder with path `.` and tag pattern `v{version}`. An existing `devkit.toml` SHALL be left unchanged.

#### Scenario: Existing Backlog.md project
- GIVEN a folder with `backlog/` and no `devkit.toml`
- WHEN `init` runs
- THEN a `devkit.toml` exists that devkit opens, and a second `init` leaves it unchanged

### AGENT-006: Init ignores the index folder
Status: approved
`init` SHALL add `.devkit/` to an existing `.gitignore` unless a line already ignores it, and SHALL NOT create a `.gitignore`. Other lines SHALL be left unchanged.

#### Scenario: Existing .gitignore
- GIVEN a `.gitignore` holding `/target`
- WHEN `init` runs twice
- THEN the file holds `/target` and exactly one `.devkit/` line

#### Scenario: No .gitignore
- GIVEN a folder without `.gitignore`
- WHEN `init` runs
- THEN no `.gitignore` exists

### AGENT-007: Install skills
Status: approved
`skills install` SHALL write every skill to `.claude/skills/` and `.agents/skills/` under the user's home folder, or under the repository root with `--project`, and SHALL report per skill whether it was created, updated, unchanged, skipped or failed. A skill that cannot be written SHALL NOT keep the others from being installed, and SHALL make the command exit non-zero. Running it again SHALL complete an interrupted install. Without `--project` it SHALL work outside a repository.

#### Scenario: Update after an upgrade
- GIVEN skills installed by an older devkit and not edited since
- WHEN `skills install` runs
- THEN every skill has the content of the running version

### AGENT-008: Edited skills are kept
Status: approved
`skills install` SHALL leave a skill folder unchanged when its files were edited after devkit wrote them, or when devkit did not write it, SHALL name each such folder, and SHALL exit non-zero. With `--force` it SHALL replace devkit's files in those folders, except in a skill folder that is a link, which it SHALL always leave unchanged. It SHALL NOT delete or change any other file.

#### Scenario: Edited skill
- GIVEN an installed `flow-spec` the user has edited
- WHEN `skills install` runs
- THEN `flow-spec` keeps the edit and is reported as skipped, and the other skills are updated

### AGENT-009: Init sets up the workflow's statuses
Status: approved
When `init` writes a `devkit.toml` and there is no `backlog/config.yml`, it SHALL write one with the statuses To Do, In Progress, Review and Done. An existing `backlog/config.yml` SHALL be left unchanged.

#### Scenario: First ticket in a new repository
- GIVEN a folder without `devkit.toml` and `backlog/`
- WHEN `init` runs and a ticket is created
- THEN the ticket can be set to Review
