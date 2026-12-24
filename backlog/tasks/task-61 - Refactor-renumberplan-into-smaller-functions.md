---
id: TASK-61
title: Refactor renumber::plan into smaller functions
status: Done
assignee: []
created_date: '2026-11-23T15:22:00Z'
updated_date: '2026-12-09T19:18:00Z'
labels:
  - refactor
milestone: m-1
dependencies: []
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
renumber::plan is 180 lines, nesting depth 6 and complexity ~48 (static-metrics review). It validates, collects references, special-cases ADR "Superseded by" lines and builds per-file changes in one body; replace_ref takes 7 parameters. Split it into named steps and bundle the shared arguments.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 plan is split so no resulting function exceeds 60 lines or nesting depth 4
- [x] #2 replace_ref takes at most 4 parameters (a small context struct carries the rest)
- [x] #3 No behaviour change: cargo fmt, clippy -D warnings and cargo test --all pass unchanged
- [x] #4 No existing test is edited to fit the move (imports excepted)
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
plan went from 180 lines (depth 6, complexity ~48) to 56 lines (depth 3); extracted references, rewrite_references, rewrite_ticket, renumbered_text, renamed_file, own_file. A Rename context struct carries ws/system/old/new/any_case, so replace_ref (now Rename::fix) takes 3 parameters instead of 7. Independent review: no blockers; the one should-fix (a forwarding wrapper) was applied.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
renumber::plan is split into named steps with no behaviour change; all checks pass. Pre-existing: own_file reads the item file twice; devkit check warns CHECK-007 for SYS-003 (unrelated).
<!-- SECTION:FINAL_SUMMARY:END -->
