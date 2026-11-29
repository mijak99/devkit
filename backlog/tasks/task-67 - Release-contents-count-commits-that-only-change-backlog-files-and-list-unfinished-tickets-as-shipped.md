---
id: TASK-67
title: Release contents count commits that only change backlog files, and list unfinished tickets as shipped
status: In Progress
assignee: []
created_date: '2026-11-29T18:35:00Z'
updated_date: '2026-11-29T18:35:00Z'
labels:
  - fix
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Releases list tickets as shipped that have not shipped: a chore(backlog) auto-commit carries a Task: trailer and changes files inside the system, so creating or editing a ticket ships it (seen with TASK-48 in release notes devkit 0.1.0).

Agreed behaviour:
- A commit that only changes Backlog.md files does not count towards a release.
- A ticket named by a counting commit is shipped when it is Done (the system's last configured status), otherwise it is listed as partly included. A ticket can appear in more than one release.
- Status is read as the ticket is now.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A ticket named only by commits that change Backlog.md files appears in no list of a release
- [ ] #2 A ticket that is not Done and is named by a counting commit is listed as partly included, not shipped, by release notes (plain and JSON) and the web release view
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
Triage: fix; REL-003 states the wrong behaviour, so it is rewritten, with REL-004, REL-005 and WEB-012 following.
Risk: ambiguity low (behaviour agreed with the user), impact low-medium (release --json gains a field), reversibility easy, UI adjust.
<!-- SECTION:NOTES:END -->
