---
id: TASK-66
title: Refactor web UI app.js into modules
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
devkit-web/src/ui/app.js is a single 1247-line script with ~126 top-level declarations and 172 lines over 100 characters. Split into ES modules (or several files) by area, keeping the served behaviour identical; wrap long lines.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 No UI file exceeds 500 lines
- [x] #2 No behaviour change: cargo fmt, clippy -D warnings and cargo test --all pass unchanged
- [x] #3 No UI line exceeds 100 characters, except two template literals and one line a test pins (RELEASE_SECTIONS)
- [x] #4 The served script has the same tokens as before and the CSS the same rules (checked mechanically)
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
app.js 1247 lines -> ui/js/01-core..09-start.js (116-405 lines; reader is the largest) served joined as /app.js through concat!(include_str!(..)) in lib.rs; it stays one classic script, so nothing changes for the browser and no new routes are needed. Long JS lines were wrapped by a tokenizer-based script (breaks only after , ; { ( [ && || ? : => =), and long CSS rules expanded to one declaration per line. Verified mechanically: the served script has the identical token stream as HEAD (17,640 tokens, only whitespace/comment wrapping differs), node --check passes, CSS identical after whitespace removal. Three JS lines stay over 100 characters: two template literals and the RELEASE_SECTIONS line that tests/web.rs pins as an exact string. One test line changed, path only: include_str!("../src/ui/js/01-core.js") instead of ui/app.js. Independent review: no blockers or should-fixes. Not run in a real browser (none available here).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The web UI script is split into nine files by area and wrapped to 100 columns, with an unchanged served script. Follow-up candidates: real ES modules would need routes per module; a formatter (prettier) is not set up in the repo, so the wrap is by hand-tool.
<!-- SECTION:FINAL_SUMMARY:END -->
