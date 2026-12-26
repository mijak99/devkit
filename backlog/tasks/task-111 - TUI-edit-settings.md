---
id: TASK-111
title: 'TUI: edit settings'
status: In Progress
assignee: []
created_date: '2026-12-26T17:58:00Z'
updated_date: '2026-12-26T20:46:00Z'
labels:
  - feat
dependencies:
  - TASK-76
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The web edits statuses, labels, systems, relation types and tag patterns; the terminal board does not (ADR 0033).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The settings WEB-009 lists can be viewed and edited
- [ ] #2 A change WEB-009 refuses is refused with the same reason
- [ ] #3 The files get the same content as the same operation in the other UIs, and are committed as auto_commit directs
- [ ] #4 The spec is updated and a test names the requirement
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
Spec required, and a UX design. Build after TASK-76. Ambiguity high, impact low, easy to reverse, UI impact new.

UX design drafted in docs/design/tui-settings-ux.md, not committed. Waiting for the user's approval before the spec and the build (flow-deliver Gate B).
<!-- SECTION:NOTES:END -->
