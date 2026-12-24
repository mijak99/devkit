---
id: TASK-63
title: 'Refactor devkit-cli main.rs: command bodies into modules'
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
devkit-cli/src/main.rs is 1038 lines with ~48 items: clap argument structs, main, a 43-branch run dispatch and many command bodies. Move command groups into modules beside agents, graph, release and search, leaving main.rs with the CLI definition and dispatch.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 main.rs is under 400 lines
- [x] #2 Each command group lives in its own module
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
main.rs 1038 -> 362 lines (clap definitions, main, run); command bodies moved verbatim into task.rs (342: view, list, create, edit, archive), maintain.rs (196: check, commit-msg hook, next, migrate, renumber), serve.rs (69: serve, tui) and common.rs (107: find, scope helpers, print_json). Items used only inside their module are private. The `/// IDS-003, IDS-004` doc comment sat above migrate; it now sits on renumber. Design docs naming main.rs updated. Independent review: no blockers or should-fixes; its visibility nit applied.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The CLI command bodies live in per-group modules; main.rs holds the CLI definition and dispatch. No behaviour change, all checks pass. Follow-up candidates: run (65 lines) and task::view (75) are still long flat dispatch/format code.
<!-- SECTION:FINAL_SUMMARY:END -->
