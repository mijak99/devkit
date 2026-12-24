---
id: TASK-8
title: Commit trailers and hook
status: Done
assignee: []
created_date: '2026-11-12 15:40'
updated_date: '2026-11-13T18:55:00Z'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-4
priority: medium
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read Task/Req/ADR trailers and legacy subject references from git history as implements relations; commit-msg hook and installer.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Trailers and legacy [TASK-n] subjects both yield implements relations (GIT-001, GIT-004)
- [x] #2 Unqualified references resolve by the commit's changed paths; a multi-system commit without qualified references is rejected by the hook (GIT-002, GIT-003)
- [x] #3 hook install writes a working commit-msg hook (GIT-003)
- [x] #4 A commit changing a requirement, ADR or design doc yields changes relations from its Task: tickets (GIT-005)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: GIT-001..005
Risk: ambiguity low, impact low, reversibility easy, UI none

Design: commits::references resolves a message for history, check --since (CHECK-008, now on the same code) and the hook. Commits become Kind::Commit items only when trace/matrix call Workspace::add_history, so task list and check stay off git log. Relations from history are declared at commit <hash> and excluded from CHECK-002, since history cannot be fixed. GIT-005 maps a commit's changed line ranges to requirement sections of the spec as committed; one changes relation per ticket and document.
Renumbered: OLD -> NEW notes resolve old IDs (IDS-004); TicketFields.renumbered_from, index record FORMAT 3.
GIT-002 spec: a commit touching no system's files resolves in the only system (added to the text). For history, such a commit in a multi-system repo resolves when exactly one system has the ID; the hook still asks for system:ID.
Hook: sh script calling this binary by absolute path; refuses to overwrite a commit-msg hook without its marker. Tested through real git commit on Windows.
Not cached: add_history reads all history per call (ponytail note in code). On this repo: every requirement reaches a commit (matrix requirement commit).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Task:/Req:/ADR: trailers and [ID] subjects become implements relations from commit items; unqualified references resolve by the commit's changed paths; Task: tickets get changes relations to the requirements, ADRs and design docs their commits change; devkit hook install writes a commit-msg hook that refuses unresolved or ambiguous references. check --since shares the resolver.
<!-- SECTION:FINAL_SUMMARY:END -->
