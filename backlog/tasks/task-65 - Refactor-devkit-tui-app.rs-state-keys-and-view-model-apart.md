---
id: TASK-65
title: 'Refactor devkit-tui app.rs: state, keys and view-model apart'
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
devkit-tui/src/app.rs is 1107 lines holding state, key handling (board_key, complexity 29), rebuild and view-model code. Split into modules for state, key handling per mode, and rebuild/view-model.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 app.rs is under 500 lines
- [x] #2 Key handling lives in its own module(s)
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
app.rs 1107 -> 332 lines (types, Prompt, open, tick, notices) plus app/{keys 239, actions 294, board 165, lines 116}; methods moved verbatim, private ones are pub(super), the public API is unchanged. Section markers (TUI-00x) moved with their code. Independent review: no blockers; its stale-marker and import-brace findings are applied. board_key (93 lines, depth 4) was moved, not reshaped.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The TUI model is split by concern (keys, actions, board building, ticket lines) with no behaviour change; all checks pass. Follow-up candidate: keys::board_key is still a 93-line match.
<!-- SECTION:FINAL_SUMMARY:END -->
