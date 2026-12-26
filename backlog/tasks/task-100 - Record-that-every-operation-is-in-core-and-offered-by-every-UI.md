---
id: TASK-100
title: Record that every operation is in core and offered by every UI
status: Review
assignee: []
created_date: '2026-12-26T17:58:00Z'
updated_date: '2026-12-26T18:13:00Z'
labels:
  - docs
dependencies: []
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Write ADR 0033, superseding ADR 0017, and link it from the design docs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 ADR 0033 states the rule and its exceptions
- [x] #2 Design docs link ADR 0033 instead of ADR 0017
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
No spec. Ambiguity low, impact low, easy to reverse, UI impact none.

The decision was agreed with the user before it was written. Not reviewed by a subagent: documents and one code comment only. fmt, clippy, the full test suite and devkit check pass.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
ADR 0033 supersedes ADR 0017: every change is one core operation that also commits, and the command line, the web and the terminal board each offer it. Exceptions are listed in the ADR. The gaps are TASK-101 to TASK-111 and the older TASK-26, 27, 58, 76 and 77.
<!-- SECTION:FINAL_SUMMARY:END -->
