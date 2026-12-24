---
id: TASK-32
title: Done column folded by default
status: Done
assignee: []
created_date: '2026-11-14T19:55:00Z'
updated_date: '2026-12-09T19:18:00Z'
labels:
  - feat
milestone: m-1
dependencies: []
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On the board, the Done column becomes overwhelming. 
It should be folded by default, only showing: 
A counter of the folded Closed items, a fold/Unfold toggle
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 cargo test passes
- [x] #2 cargo clippy -- -D warnings passes
- [x] #3 cargo fmt --check passes
- [x] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat. Spec required (extend docs/specs/web.md, board requirements). Risk: ambiguity low, impact radius low, reversibility easy, UI impact adjust.

Implemented WEB-016: last column folded unless localStorage devkit.doneOpen=1; drops on it still work. Test checks the served JS/CSS (no browser test harness exists). Gates A/B: all Proceed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Done column is folded by default, showing count and Unfold/Fold toggle, remembered per browser. Spec WEB-016, web-ux.md updated.
<!-- SECTION:FINAL_SUMMARY:END -->
