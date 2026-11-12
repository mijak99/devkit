---
capability: Agent guidance
code: AGENT
---
# Agent guidance

Purpose: agents learn how to use devkit from devkit itself, in the version they are running.

## Requirements

### AGENT-001: Usage skill
Ticket: TASK-15 · Status: approved
The devkit repository SHALL contain a Claude Code plugin named `devkit` with a skill `use` describing the commands, output formats, reference syntax, commit trailers and `check`.

### AGENT-002: Versioned with the binary
Ticket: TASK-15 · Status: approved
The plugin's version SHALL equal the version of the binary it documents.

### AGENT-003: Instructions command
Ticket: TASK-15 · Status: approved
`instructions [topic]` SHALL print the usage guide, generated from the same source as the skill, for agents without the plugin.

### AGENT-004: Init writes agent pointers
Ticket: TASK-15 · Status: approved
`init` SHALL write or update a marked block in `AGENTS.md` and `CLAUDE.md` that tells agents to run `devkit instructions`. Content outside the block SHALL be left unchanged.

#### Scenario: Existing CLAUDE.md
- GIVEN a CLAUDE.md with project rules and no devkit block
- WHEN `init` runs twice
- THEN the file holds the project rules unchanged and exactly one devkit block
