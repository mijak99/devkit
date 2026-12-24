---
id: TASK-17
title: 'flow: commit trailers'
status: Done
assignee: []
created_date: '2026-11-12T20:14:00Z'
updated_date: '2026-11-13T18:55:00Z'
labels:
  - chore
milestone: m-1
dependencies:
  - TASK-8
  - TASK-14
priority: medium
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Change flow in mijak99/ai-skills (local checkout: ~/local/ai-skills) so flow:deliver writes commit references as Task:/Req: trailers and documents rely on them for provenance. Split from TASK-14, which covers the backend choice.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 flow:deliver writes Task:/Req: trailers
- [x] #2 flow README conventions and the ai-skills CLAUDE.md traceability rule describe trailers
- [x] #3 Specs, ADRs and design docs carry no Ticket:/Tickets: lines; flow:deliver relies on Task: trailers for provenance
- [x] #4 plugin.json version bumped
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: chore; no spec. Changes another repository (mijak99/ai-skills). Split from TASK-14.
Risk: ambiguity low, impact high (changes the workflow for every repo using flow), reversibility easy, UI none

Done in ai-skills 6249308 (flow 0.1.10): deliver step 7 and the Definition of Done use Task:/Req:/ADR: trailers; adr, design and spec skills drop Ticket:/Tickets: lines and ticket IDs from documents, with the Task: trailers as provenance; flow README and ai-skills CLAUDE.md describe it and mention devkit hook install. devkit's own specs, ADRs and design docs already carry no Ticket: lines.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
flow writes provenance into commit trailers (Task:, Req:, ADR:) and keeps ticket IDs out of specs, ADRs and design docs; devkit reads those trailers (TASK-8). Flow 0.1.10.
<!-- SECTION:FINAL_SUMMARY:END -->
