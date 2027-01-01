---
id: TASK-54
title: Search reads every ticket file on each query; the terminal board runs it on every keystroke
status: Done
assignee: []
created_date: '2026-11-19T20:26:00Z'
updated_date: '2027-01-01T14:48:00Z'
labels:
  - perf
dependencies: []
release: 0.5.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
search::search reads every searched file per query (ponytail comment in crates/devkit-core/src/search.rs). The terminal board's live search runs it on each keystroke, so a repository with many tickets pays that per key. Keep the text in the index (or cache it per file) so a query does not reopen files. Found in review of the terminal UI.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Search results and ordering are unchanged for CLI, web and terminal
- [x] #2 Within one running process (serve, terminal board), a query does not read files that are unchanged since they were last read
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 cargo clippy -- -D warnings passes
- [x] #2 cargo fmt --check passes
- [x] #3 devkit check passes
- [x] #4 tests selected by flow-deliver pass
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Text is cached per process in search::content, keyed by path and checked by modification time and length (the index's rule). Item pages use it too. Kept out of the SQLite index, whose rows every command loads.
Measured (release, 2,000 tickets of about 2 KB, one word without hits): 55 ms per query before; after, 77 ms for the first (one sample) and 31-35 ms for each later one. What remains is checking each file's time and length, and matching.
Left as is from review: a first read looks the file up twice (stamp, then read), which a single devkit search also pays.
Tests run: all of devkit-core, devkit-tui, devkit-web and devkit-cli; after review, comment and doc wording only, the new search test again. Criterion 1 was narrowed to one running process, as agreed with the user.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Searching in the terminal board and the web UI reads a file again only when its modification time or length changed; matching and order are unchanged. A separate devkit search process still reads every file it searches. Design docs (architecture.md, web.md) now agree that the index holds no search text. No new spec or ADR. Independent review: approved, no blockers.
<!-- SECTION:FINAL_SUMMARY:END -->
