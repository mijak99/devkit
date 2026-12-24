---
id: TASK-6
title: Consistency check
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
The check command with one rule per requirement, severities, file:line findings and exit status, suitable as a CI step.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each rule CHECK-002..009 and CHECK-011 has a failing and a passing fixture
- [x] #2 Exit status is non-zero only when an error-level finding exists (CHECK-001)
- [x] #3 The ADR immutability rule uses git history to find the acceptance commit and accepts migration commits (CHECK-004)
- [x] #4 The end-state word list is configurable in devkit.toml (CHECK-006)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: CHECK-001..009, CHECK-011
Risk: ambiguity low, impact low, reversibility easy, UI none

Decisions: git through the git command (core::git), with message_refs for Task:/Req:/ADR: trailers and [REF] subject items as the start of TASK-8. Parse problems surface as rule read errors. CHECK-006 skips fenced and inline code. CHECK-009 skips archived tickets. CHECK-004 counts uncommitted changes. GIT-002: a commit touching no system's files resolves in the only system when there is one. A scoped check keeps findings in that system's files and about commits.
First run on this repo: CHECK-004 errors on all 12 ADRs, edited after acceptance in planning commits (e5327f6 Ticket: lines, e928565 CMT- to GIT-, eeebd7a ADR 0012 decision text). User chose a baseline: [check] adr_baseline = 44f5081 in devkit.toml; CHECK-004 spec text gained the exception. CHECK-006 flagged its own spec's word list (now in code spans) and relations.md (reworded).
TicketFields gained final_summary; index record FORMAT 2. CI checks out full history and runs devkit check after the tests (user approved). config.yml DoD default reads devkit check passes.
Now: 0 errors, 36 warnings (CHECK-007, unbuilt capabilities).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
devkit check with rules CHECK-002..009 and CHECK-011 plus read errors: path:line findings, plain or JSON, exit 1 only on errors. ADR immutability from git history with migration commits and a configurable baseline; commit trailers with --since; end-state word list configurable. Each rule has a passing and a failing fixture; CI runs check.
<!-- SECTION:FINAL_SUMMARY:END -->
