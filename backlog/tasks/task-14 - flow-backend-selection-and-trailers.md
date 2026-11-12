---
id: TASK-14
title: 'flow: backend selection and trailers'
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
Change the flow plugin in mijak99/ai-skills so it calls devkit when the repository has a devkit.toml and backlog otherwise, and writes commit references as trailers. flow stays in ai-skills and keeps working on Backlog.md-only repositories (ADR 0011).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every flow skill picks devkit or backlog by the presence of devkit.toml; the commands are otherwise identical
- [ ] #2 flow:deliver writes Task:/Req: trailers
- [ ] #3 flow README conventions and the ai-skills CLAUDE.md traceability rule describe trailers and the backend choice
- [ ] #4 flow on a Backlog.md-only repository works as before
- [ ] #5 flow:spec recommends capability codes of 3-5 letters: a short word or standard abbreviation (STORE, LINK, AGENT)
- [ ] #6 flow:spec uses statuses approved and future; removed and superseded requirements are deleted, not tombstoned; drafts stay on branches
- [ ] #7 Specs, ADRs and design docs carry no Ticket:/Tickets: lines; flow:deliver relies on Task: trailers for provenance
- [ ] #8 flow:spec finds the next free requirement ID from the git history of the specs, so deleted IDs are not reused
- [ ] #9 plugin.json version bumped
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: chore; no spec. Changes another repository (mijak99/ai-skills).
Risk: ambiguity low, impact high (changes the workflow for every repo using flow), reversibility easy, UI none
<!-- SECTION:NOTES:END -->
