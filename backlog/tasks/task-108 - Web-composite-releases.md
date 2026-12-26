---
id: TASK-108
title: 'Web: composite releases'
status: Review
assignee: []
created_date: '2026-12-26T17:58:00Z'
updated_date: '2026-12-26T19:11:00Z'
labels:
  - feat
dependencies: []
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Composite releases can be made only from the CLI (ADR 0033, REL-006).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The spec is updated and a test names the requirement
- [x] #2 The Releases page shows the system's composite releases
- [x] #3 They are shown as release show gives them, not validated (REL-006)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 cargo test passes
- [x] #2 cargo clippy -- -D warnings passes
- [x] #3 cargo fmt --check passes
- [x] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spec required. Ambiguity low, impact low, a pushed tag is hard to reverse, UI impact adjust.

Corrected: the ticket said composite releases can be made from the CLI and are checked for compatibility. They cannot: release show only displays a hand-written releases/<name>.toml, and compatibility checks are REL-007, status future. So this ticket is about showing them.

Implemented in d6823b5. Independent review: one blocker (release list did not name them for a system without a tag pattern) and four should-fix, all fixed. release list --json gains a composites field. The terminal board gets them with TASK-107.

Re-review of the fixes: no findings. The browser test passes.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The web's unreleased page and release list show a system's composite releases, as release show gives them, also for a system without a tag pattern (WEB-020, REL-006).
<!-- SECTION:FINAL_SUMMARY:END -->
