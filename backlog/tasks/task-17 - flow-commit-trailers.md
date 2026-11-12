---
id: TASK-17
title: 'flow: commit trailers'
status: To Do
assignee: []
created_date: '2026-11-12T20:14:00Z'
updated_date: '2026-11-12T20:14:00Z'
labels:
  - chore
milestone: m-1
dependencies:
  - TASK-8
  - TASK-14
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Change flow in mijak99/ai-skills (local checkout: ~/local/ai-skills) so flow:deliver writes commit references as Task:/Req: trailers and documents rely on them for provenance. Split from TASK-14, which covers the backend choice.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 flow:deliver writes Task:/Req: trailers
- [ ] #2 flow README conventions and the ai-skills CLAUDE.md traceability rule describe trailers
- [ ] #3 Specs, ADRs and design docs carry no Ticket:/Tickets: lines; flow:deliver relies on Task: trailers for provenance
- [ ] #4 plugin.json version bumped
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: chore; no spec. Changes another repository (mijak99/ai-skills). Split from TASK-14.
Risk: ambiguity low, impact high (changes the workflow for every repo using flow), reversibility easy, UI none
<!-- SECTION:NOTES:END -->
