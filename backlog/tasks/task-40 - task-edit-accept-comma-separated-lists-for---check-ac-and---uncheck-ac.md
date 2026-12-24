---
id: TASK-40
title: 'task edit: accept comma-separated lists for --check-ac and --uncheck-ac'
status: Done
assignee: []
created_date: '2026-11-15T18:01:00Z'
updated_date: '2026-12-09T19:18:00Z'
labels:
  - fix
milestone: m-1
dependencies: []
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
`--check-ac 1,2,3` fails with 'invalid digit found in string'; only repeated flags work. Every other list flag (labels, status) accepts commas.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Comma-separated indexes work for check-ac and uncheck-ac, and repeated flags still work
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added value_delimiter ',' to both flags in task edit; the CLI test now uses --check-ac 1,2.
<!-- SECTION:FINAL_SUMMARY:END -->
