---
id: TASK-39
title: backlog search equivalent
status: Done
assignee: []
created_date: '2026-11-14T23:17:00Z'
updated_date: '2026-12-09T19:18:00Z'
labels:
  - feat
milestone: m-1
dependencies: []
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
CLI need to have a 'backlog search' equivalent
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Search moved from devkit-web to devkit-core::search (Filter, Query, search, content); the web API now calls it and its output is unchanged (web tests pass untouched). New devkit search takes words, --kind, -s/-l/-m/-a/--priority (one value each, as in the web UI), --limit (default 200) and --json; the JSON envelope kind search is in docs/schema/v1.json. A filter limits the search to tickets, as in the web UI. Scope follows the usual rule: --system, else the system holding the working directory, else all. Spec CLI-009; design cli.md and web.md; plugin skill table updated.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
devkit search finds tickets, requirements, ADRs and design documents by their words, with kind and ticket filters, a limit, plain text and schema-validated JSON, sharing one implementation with the web UI. fmt, clippy, tests and devkit check pass (one earlier SYS-003 warning).
<!-- SECTION:FINAL_SUMMARY:END -->
