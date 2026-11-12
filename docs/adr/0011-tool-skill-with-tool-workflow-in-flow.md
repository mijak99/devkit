# 0011. Usage skill ships with devkit; workflow stays in flow
Status: Accepted
Date: 2026-11-12
Ticket: TASK-15
Specs: AGENT-001, AGENT-002, AGENT-003, AGENT-004

## Context
Agents need to know how to call devkit. The flow plugin in mijak99/ai-skills holds the workflow (triage, spec, design, ADR, deliver) and must keep working on repositories that use Backlog.md without devkit. Backlog.md ships its own agent guidance through `init` and an `instructions` command.

## Decision
devkit ships a `devkit` plugin with a tool-usage skill (`devkit:use`) and an `instructions` command from the same source, versioned with the binary. Workflow rules stay in flow, which uses devkit when the repository has a `devkit.toml` and Backlog.md otherwise.

## Alternatives
- Move flow into devkit: conventions and parser change in one commit, but flow becomes devkit-only.
- Usage notes inside flow: flow would carry two tools' details and drift from the binary.

## Consequences
- Two plugins for a devkit repository: `devkit` (how to call it) and `flow` (what to do).
- A flow convention change that devkit parses needs coordinated releases of both.
