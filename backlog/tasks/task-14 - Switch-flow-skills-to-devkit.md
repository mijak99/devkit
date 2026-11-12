---
id: TASK-14
title: Switch flow skills to devkit
status: To Do
assignee: []
created_date: '2026-11-12 15:40'
labels:
  - chore
milestone: m-1
dependencies:
  - TASK-3
  - TASK-8
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Change the flow plugin in mijak99/ai-skills to call devkit instead of backlog and to write commit trailers instead of subject references; update its README conventions and bump the plugin version.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 All flow skills call devkit; no backlog command remains
- [ ] #2 flow:deliver writes Task:/Req: trailers
- [ ] #3 flow README conventions and the repo CLAUDE.md traceability rule describe trailers
- [ ] #4 plugin.json version bumped
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: chore; no spec. Changes another repository (mijak99/ai-skills).
Risk: ambiguity low, impact high (changes the workflow for every repo using flow), reversibility easy, UI none
<!-- SECTION:NOTES:END -->
