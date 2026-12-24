---
id: TASK-15
title: devkit agent plugin, init and instructions
status: Done
assignee: []
created_date: '2026-11-12 15:58'
updated_date: '2026-11-14T19:00:00Z'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-3
priority: high
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Add the `devkit` Claude Code plugin under plugin/ with the `use` skill, the `instructions` command generated from the same source, and `init` writing marked agent blocks into AGENTS.md and CLAUDE.md. The skill covers tool usage only; workflow stays in flow (ADR 0011).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 plugin/ installs with claude --plugin-dir and exposes devkit:use (AGENT-001)
- [x] #2 A release check fails when the plugin version differs from the binary version (AGENT-002)
- [x] #3 instructions output and the skill body come from one source file (AGENT-003)
- [x] #4 The AGENT-004 scenario passes for both AGENTS.md and CLAUDE.md
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: AGENT-001..004
Risk: ambiguity low, impact low, reversibility easy, UI none

plugin/ passes `claude plugin validate`. The skill file is embedded with include_str!, so instructions and devkit:use cannot drift (AGENT-003). AGENT-002's release check is the CLI test plugin_matches_the_binary, which runs in CI. init and instructions run without devkit.toml. Not run on this repository: its CLAUDE.md asks for `cargo run` rather than an installed devkit, so the generic block would mislead here.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Adds the devkit Claude Code plugin (plugin/, skill devkit:use) covering commands, output, references, commit trailers and check; devkit instructions [topic] prints the same file; devkit init writes a marked block pointing to devkit instructions into AGENTS.md and CLAUDE.md, idempotently and leaving other text alone.
<!-- SECTION:FINAL_SUMMARY:END -->
