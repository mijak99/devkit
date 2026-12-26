---
id: TASK-80
title: Filter on release in tui
status: In Progress
assignee: []
created_date: '2026-12-20T19:53:00Z'
updated_date: '2026-12-26T13:19:00Z'
labels:
  - feat
dependencies: []
release: 0.3.0
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The terminal board's f filter offers release, with the releases the shown system's tickets name, highest version first
- [ ] #2 A release filter narrows the board to the tickets in that release and combines with words and the other filters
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
Triage: feat, spec needed (TUI-006 changes). Ambiguity low, impact radius low, reversibility easy, UI impact adjust. The web board's filter is TASK-96; the matching is in devkit-core so that it can use it.
<!-- SECTION:NOTES:END -->
