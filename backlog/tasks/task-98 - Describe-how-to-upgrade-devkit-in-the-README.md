---
id: TASK-98
title: Describe how to upgrade devkit in the README
status: In Progress
assignee: []
created_date: '2026-12-26T15:05:00Z'
updated_date: '2026-12-26T15:05:00Z'
labels:
  - docs
dependencies: []
release: 0.3.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The upgrade steps exist but are spread over the README, specs and design documents, and the README never mentions migrate or running init again. A user with a deployed devkit needs one place that says what to run, on the machine and in each repository.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The README has one Upgrading section with the steps for the machine and for each repository, in order
- [ ] #2 It covers moving from cargo install to the install script, including the old binary and the commit hook
- [ ] #3 It says how existing repositories get the Review status
- [ ] #4 The commands in it have been run as written, except the install script, which needs a published release
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
