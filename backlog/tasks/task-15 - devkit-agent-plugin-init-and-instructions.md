---
id: TASK-15
title: devkit agent plugin, init and instructions
status: To Do
assignee: []
created_date: '2026-11-12 15:58'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-3
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Add the `devkit` Claude Code plugin under plugin/ with the `use` skill, the `instructions` command generated from the same source, and `init` writing marked agent blocks into AGENTS.md and CLAUDE.md. The skill covers tool usage only; workflow stays in flow (ADR 0011).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 plugin/ installs with claude --plugin-dir and exposes devkit:use (AGENT-001)
- [ ] #2 A release check fails when the plugin version differs from the binary version (AGENT-002)
- [ ] #3 instructions output and the skill body come from one source file (AGENT-003)
- [ ] #4 The AGENT-004 scenario passes for both AGENTS.md and CLAUDE.md
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: AGENT-001..004
Risk: ambiguity low, impact low, reversibility easy, UI none
<!-- SECTION:NOTES:END -->
