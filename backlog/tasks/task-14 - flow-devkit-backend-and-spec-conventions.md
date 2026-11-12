---
id: TASK-14
title: 'flow: devkit backend and spec conventions'
status: To Do
assignee: []
created_date: '2026-11-12 15:40'
updated_date: '2026-11-12T20:14:00Z'
labels:
  - chore
milestone: m-1
dependencies:
  - TASK-3
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Change the flow plugin in mijak99/ai-skills (local checkout: ~/local/ai-skills) so it calls devkit when the repository has a devkit.toml and backlog otherwise, and update flow:spec's conventions. flow stays in ai-skills and keeps working on Backlog.md-only repositories (ADR 0011). Commit trailers are TASK-17.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every flow skill picks devkit or backlog by the presence of devkit.toml; the commands are otherwise identical
- [ ] #2 flow README conventions and the ai-skills CLAUDE.md describe the backend choice
- [ ] #3 flow on a Backlog.md-only repository works as before
- [ ] #4 flow:spec recommends capability codes of 3-5 letters: a short word or standard abbreviation (STORE, LINK, AGENT)
- [ ] #5 flow:spec uses statuses approved and future; removed and superseded requirements are deleted, not tombstoned; drafts stay on branches
- [ ] #6 plugin.json version bumped
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: chore; no spec. Changes another repository (mijak99/ai-skills).
Risk: ambiguity low, impact high (changes the workflow for every repo using flow), reversibility easy, UI none

Split: trailer ACs (deliver writes Task:/Req: trailers, README/CLAUDE.md trailer rule, no Ticket: lines in docs) moved to TASK-17, which depends on TASK-8. This ticket now needs only TASK-3.
<!-- SECTION:NOTES:END -->
