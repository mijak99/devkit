---
id: TASK-57
title: Serve the web board beside the terminal board
status: Done
assignee: []
created_date: '2026-11-20T07:44:00Z'
updated_date: '2026-12-09T19:18:00Z'
labels:
  - feat
milestone: m-1
dependencies: []
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
devkit tui --serve [--port N] [--open] serves the web board on 127.0.0.1 while the terminal board runs, and shows the web address in the terminal board's footer. Off by default; the server ends with the board.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 tui --serve serves the web board while the terminal board runs; without it nothing is served
- [x] #2 The footer shows the address for as long as the board runs
- [x] #3 Spec, design and tests name the requirement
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
Composed in the CLI (tui in main.rs): the tui crate still does not depend on the web crate. The terminal check runs before binding or opening. bind sets the 3 s file-walk cache process-wide, so under --serve a file added or removed shows on the board up to 3 s late (noted in design). The footer keys are cut where the address begins (100 columns: the q quit hint is hidden; ? shows all keys). Review: dimmed address, terminal-check ordering and nits fixed. Not covered by a test: that --serve actually serves (the server is tested in the web crate; the composition needs a terminal).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
devkit tui --serve [--port N] [--open] serves the web board on 127.0.0.1 beside the terminal board and shows its address right-aligned in the footer. Off by default; --port and --open without --serve are usage errors; the browser opens only with --open. Spec TUI-011 and the tui, tui-ux and cli designs are updated. Follow-up candidate: an end-to-end test of the composition that needs a pty.
<!-- SECTION:FINAL_SUMMARY:END -->
