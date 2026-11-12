# 0009. CLI first, no MCP server
Status: Accepted
Date: 2026-11-12
Ticket: TASK-3
Specs: CLI-003

## Context
The flow skills drive the tool from Claude Code through shell commands. MCP adds reach to clients without a shell.

## Decision
Agents use the CLI with `--plain` and `--json` output. There is no MCP server.

## Alternatives
- MCP server alongside the CLI: more discoverable, a second interface to keep in step.

## Consequences
- Clients without a shell cannot use devkit; an MCP adapter over the core stays possible.
