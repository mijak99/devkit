---
id: TASK-66
title: Refactor web UI app.js into modules
status: In Progress
assignee: []
created_date: '2026-11-23T15:22:00Z'
updated_date: '2026-11-23T15:45:00Z'
labels:
  - refactor
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
devkit-web/src/ui/app.js is a single 1247-line script with ~126 top-level declarations and 172 lines over 100 characters. Split into ES modules (or several files) by area, keeping the served behaviour identical; wrap long lines.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 No UI file exceeds 500 lines
- [ ] #2 No behaviour change: cargo fmt, clippy -D warnings and cargo test --all pass unchanged
- [ ] #3 No UI line exceeds 100 characters, except two template literals and one line a test pins (RELEASE_SECTIONS)
- [ ] #4 The served script has the same tokens as before and the CSS the same rules (checked mechanically)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
