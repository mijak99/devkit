---
id: TASK-62
title: Refactor workspace.rs into parse, sources, history and write modules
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
devkit-core/src/workspace.rs was 1272 lines mixing the Workspace model, per-kind parsing (spec, adr, design, test, backlog), source listing and globbing, git history and transactional writes. Split into workspace/{parse,sources,history,write}.rs, keeping the public API unchanged; route directory listing through one helper.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 workspace.rs and each new module are under 600 lines
- [x] #2 The public API of devkit-core::workspace is unchanged
- [x] #3 No behaviour change: cargo fmt, clippy -D warnings and cargo test --all pass unchanged
- [x] #4 No existing test is edited to fit the move (imports excepted)
- [x] #5 Directory listing goes through one helper; the three walkers that differ in filter and recursion stay separate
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
workspace.rs 1272 -> 380 lines plus workspace/{parse 344, sources 303, history 153, write 205}. Module is `sources`, not `fs`, because `fs` collides with std::fs in the parent. write_all_failing_at (78 lines) became a private Batch with verify/stage/swap/undo steps; add_history 74 -> 42 lines. md_files::walk, dirs_below and files_below stay separate: they differ in recursion, skip list and file filter, so only the read_dir iteration is shared (entries()). Design docs naming workspace.rs symbols updated. Independent review: no blockers; its should-fixes (design doc source lists, mod declarations at top, AC #3 wording) are applied.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
workspace.rs is split into four modules behind an unchanged public API (Change and remember_walks re-exported); all checks pass. Follow-up candidate: the three directory walkers could share one visitor if a fourth appears.
<!-- SECTION:FINAL_SUMMARY:END -->
