---
id: TASK-59
title: 'TUI freezes on large repos: change check walks the repo on the key thread'
status: Done
assignee: []
created_date: '2026-11-22T19:35:00Z'
updated_date: '2026-12-09T19:18:00Z'
labels:
  - perf
milestone: m-1
dependencies: []
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The terminal board compares the change stamp every 300 ms on the thread that handles keys. A tests pattern with ** lists every folder below its base, node_modules included, so on a large repository the cursor lags. Prune the walk, remember it in the TUI as the web server does, and run the check on its own thread.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A ** tests pattern does not descend into .git, .devkit, node_modules or target
- [x] #2 The terminal board repeats the walk behind a tests pattern at most every 3 s
- [x] #3 Key presses do not wait for the change check; changes still show within about a second
- [x] #4 Spec, design and a new ADR describe the end state and are covered by tests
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
Review (fresh subagent) found one blocker and five should-fix items; all addressed except two, noted here. Not addressed: (1) ADR 0021 is not marked amended, because Supersedes replaces a whole ADR and 0021's other decisions stand; ADR 0024 names the loop change in its Decision. (2) Reloads triggered by a key (a refused write) still read the workspace on the key thread; documented in design/tui.md and ADR 0024. No second review pass was run on the fixes. Not measured on a large repository; the cost was found by reading the code. Behaviour change: a `**` no longer enters folders named .git, .devkit, node_modules or target at any depth; spell the path out to include one.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The terminal board takes the repository stamp on its own thread, remembers file walks for 3 s as under serve, and a `**` in a `tests` pattern skips .git, .devkit, node_modules and target. Spec (TUI-007, LINK-005), design, README and ADR 0024 are updated; tests cover each. Follow-up candidates: honour .gitignore via the `ignore` crate; move key-triggered reloads off the key thread; measure on a large repository.
<!-- SECTION:FINAL_SUMMARY:END -->
