---
id: TASK-14
title: 'flow: devkit backend and spec conventions'
status: Done
assignee: []
created_date: '2026-11-12 15:40'
updated_date: '2026-11-13T18:55:00Z'
labels:
  - chore
milestone: m-1
dependencies:
  - TASK-3
priority: medium
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Change the flow plugin in mijak99/ai-skills (local checkout: ~/local/ai-skills) so it calls devkit when the repository has a devkit.toml and backlog otherwise, and update flow:spec's conventions. flow stays in ai-skills and keeps working on Backlog.md-only repositories (ADR 0011). Commit trailers are TASK-17.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every flow skill picks devkit or backlog by the presence of devkit.toml; the commands are otherwise identical
- [x] #2 flow README conventions and the ai-skills CLAUDE.md describe the backend choice
- [x] #3 flow on a Backlog.md-only repository works as before
- [x] #4 flow:spec recommends capability codes of 3-5 letters: a short word or standard abbreviation (STORE, LINK, AGENT)
- [x] #5 flow:spec uses statuses approved and future; removed and superseded requirements are deleted, not tombstoned; drafts stay on branches
- [x] #6 plugin.json version bumped
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: chore; no spec. Changes another repository (mijak99/ai-skills).
Risk: ambiguity low, impact high (changes the workflow for every repo using flow), reversibility easy, UI none

Split: trailer ACs (deliver writes Task:/Req: trailers, README/CLAUDE.md trailer rule, no Ticket: lines in docs) moved to TASK-17, which depends on TASK-8. This ticket now needs only TASK-3.

Done in ai-skills 9651f6c (flow 0.1.9, committed by the user): triage, deliver and spec run devkit with the same arguments when the repository root has a devkit.toml, never falling back to backlog; flow README Tickets bullet and ai-skills CLAUDE.md rule that skills use only commands and flags devkit takes. flow:spec: 3-5 letter capability codes, statuses approved and future, removed or superseded requirements deleted, drafts on branches, template Status: approved.
Backlog.md-only repositories: unchanged, since the switch is conditional on devkit.toml. Ticket: lines and the add-the-ticket-to-Ticket: rule stay for TASK-17.
devkit installed with cargo install --path crates/devkit-cli; this hand-over ran through it.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
flow picks devkit over backlog by the presence of devkit.toml, with identical commands, and flow:spec follows devkit's requirement conventions (codes, approved/future, delete instead of tombstone). flow 0.1.9.
<!-- SECTION:FINAL_SUMMARY:END -->
