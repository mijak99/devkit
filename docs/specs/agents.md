---
capability: Agent guidance
code: AGENT
---
# Agent guidance

Purpose: agents learn how to use devkit from devkit itself, in the version they are running.

## Requirements

### AGENT-001: Usage skill
Status: approved
The devkit repository SHALL contain a Claude Code plugin named `devkit` with a skill `use` describing the commands, output formats, reference syntax, commit trailers and `check`.

### AGENT-002: Versioned with the binary
Status: approved
The plugin's version SHALL equal the version of the binary it documents.

### AGENT-003: Instructions command
Status: approved
`instructions [topic]` SHALL print the usage guide, generated from the same source as the skill, for agents without the plugin.

### AGENT-004: Init writes agent pointers
Status: approved
`init` SHALL write or update a marked block in `AGENTS.md` and `CLAUDE.md` that tells agents to run `devkit instructions`. Content outside the block SHALL be left unchanged.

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
