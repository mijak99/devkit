---
id: TASK-74
title: New tickets default to first state
status: Review
assignee: []
created_date: '2026-12-09T20:09:00Z'
updated_date: '2026-12-11T17:47:00Z'
labels:
  - fix
milestone: m-1
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
currently a new ticket gets the state of the selected TUI column. A new ticket should always end up in the first column.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Removed the TUI's status override, so `n` goes through the core default (default_status) like task create and the web page. 'First column' is read as the default status; they differ only if default_status is set to another status in Settings. fmt, clippy, tests and devkit check pass. Review: no blockers; spec wording about the selection under a search/filter fixed. Left: the test fixture's default status is also the first status.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A ticket created in the TUI now takes the default status, whichever column is selected. Follow-up candidate (pre-existing, read from code, not reproduced): config.yml with custom statuses and no default_status falls back to "To Do" even when unlisted; falling back to the first status would fix it.
<!-- SECTION:FINAL_SUMMARY:END -->
