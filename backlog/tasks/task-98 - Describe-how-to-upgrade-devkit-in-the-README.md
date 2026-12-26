---
id: TASK-98
title: Describe how to upgrade devkit in the README
status: Review
assignee: []
created_date: '2026-12-26T15:05:00Z'
updated_date: '2026-12-26T15:08:00Z'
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
- [x] #1 The README has one Upgrading section with the steps for the machine and for each repository, in order
- [x] #2 It covers moving from cargo install to the install script, including the old binary and the commit hook
- [x] #3 It says how existing repositories get the Review status
- [x] #4 The commands in it have been run as written, except the install script, which needs a published release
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
Triage: docs, no spec, no design or ADR; all stop-gate factors Proceed.

Verified in scratch folders: init, hook install, skills install (with and without --project), migrate, migrate --dry-run, check and cargo uninstall devkit-cli. No migrations exist yet, so migrate had nothing to do. A commit is rejected when the binary the hook names is gone, and works again after hook install. Not run: the install script, which needs the published 0.3.0. Not tested: whether a running devkit blocks cargo uninstall.

fmt, clippy and the full test suite passed, in a working tree that also held unrelated uncommitted web changes.

Independent review: one blocker (the move from cargo install came after steps that depend on it) and two should-fix (older plugins, the Review status step), all fixed, as were the nits.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The README has an Upgrading section: the steps for each machine, then for each repository, in order. It covers moving from cargo install to the install command, reinstalling the commit hook, the older Claude Code plugins, the Review status and migrate.

Follow-up candidates: the 0.3.0 plan has no upgrade notes yet; the Releasing steps do not ask for any; TASK-36 should be done before the first real migration.
<!-- SECTION:FINAL_SUMMARY:END -->
