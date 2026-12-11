---
id: TASK-71
title: 'Planned releases: plan files, release field, plan versus reality (core and CLI)'
status: Review
assignee: []
created_date: '2026-12-09T19:36:00Z'
updated_date: '2026-12-11T17:55:00Z'
labels:
  - feat
dependencies: []
release: 0.2.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A release can be planned before it is tagged (ADR 0026, proposed). Agreed behaviour:
- A planned release is a file backlog/releases/<version>.md: version, optional title/goal, and the draft release notes as its text. It is per system. Planned until its tag exists, released after; no status is stored.
- A ticket joins a planned release with a release: <version> frontmatter key (task edit --release <version>; --release "" clears). One planned release per ticket; Backlog.md keeps the unknown key.
- The version is editable until the tag exists: renaming rewrites the file and the tickets' release values. After the tag it is refused.
- release plan <system> <version> creates a plan; release list shows planned and tagged releases; release notes <system> <version> on a planned version shows the plan against what the commits say: ready (planned, done), not finished (planned, not done), not planned (named by unreleased commits, assigned to no release), and a warning when the version is not higher than the latest tag.
- release create <system> <version> uses the plan's draft notes as the tag message when there are some (else generated, as today), and still works without a plan. It writes nothing but the tag. Planned tickets that are not done stay assigned to the now tagged release and show as slipped; moving them is a Planning action.
- Milestones are untouched; a ticket can have both a milestone and a release.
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
ADR 0026 approved by the user, with one change: making a release clears the release value of the planned tickets that are not done (no slipped state); done tickets keep it. The tag is created first, then the tickets are edited. Supersedes the 'stay assigned and show as slipped' line in this description.

Delivered core and CLI: plans.rs (plan files, review, rename, clear_unfinished), TicketFields.release and TicketEdit.release with validation, releases::create uses the plan's notes and clears unfinished planned tickets after the tag, release plan/list/notes/create in the CLI, schema v1 release-plan, release-list.planned, release-created.cleared, task release.
Decisions: plan files are read by the releases code, not as workspace items (no item page, search or check yet; ADR consequence reworded); a file is a plan only when its frontmatter has a valid version; plan writes are committed like ticket edits (auto_commit) with Task trailers for renamed tickets; not planned = named by unreleased commits and in no release at all; archived tickets keep the old version on a rename.
Review: two blockers fixed (commit warning dropped when clearing; rename of an uncommitted plan failed to commit), plus hand-written plan robustness, no-op edits, tests and docs; one re-review, the last small fixes were not re-reviewed.
Not done: the web refresh does not watch backlog/releases (TASK-72).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Releases can be planned: release plan creates/edits/renames a plan file (goal, draft notes, version), task edit --release puts tickets in it, release notes <planned version> reviews it against the commits, and release create tags with the draft notes and then clears the release of planned tickets that are not done. All checks pass; devkit check has only the SYS-003 warning. Follow-ups: TASK-72 (web), TASK-73 (promote a milestone).
<!-- SECTION:FINAL_SUMMARY:END -->
