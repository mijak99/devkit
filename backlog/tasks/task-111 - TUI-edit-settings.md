---
id: TASK-111
title: 'TUI: edit settings'
status: Review
assignee: []
created_date: '2026-12-26T17:58:00Z'
updated_date: '2026-12-26T21:17:00Z'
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
- [x] #1 The settings WEB-009 lists can be viewed and edited
- [x] #2 A change WEB-009 refuses is refused with the same reason
- [x] #3 The files get the same content as the same operation in the other UIs, and are committed as auto_commit directs
- [x] #4 The spec is updated and a test names the requirement
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 cargo test passes
- [x] #2 cargo clippy -- -D warnings passes
- [x] #3 cargo fmt --check passes
- [x] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spec required, and a UX design. Build after TASK-76. Ambiguity high, impact low, easy to reverse, UI impact new.

UX design drafted in docs/design/tui-settings-ux.md, not committed. Waiting for the user's approval before the spec and the build (flow-deliver Gate B).

Implemented in f5c7180. Built after docs/design/tui-settings-ux.md, which the user approved. Commits 67a1485, 0355e1c and f5c7180. The first review found two blockers (systems added or removed were not known to the views, a milestone changed on disk was overwritten) and six should-fix; the re-review found two more blockers (a prompt or ticket of a removed system ended up in another one) and three should-fix. All fixed, with tests. The last commit was not reviewed again. Not tried by hand in a real terminal.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
View 5 of the terminal UI lists and edits statuses, labels, milestones, systems and relation types through core's settings operations, with the refusals the web gives (TUI-018). Core refuses milestone changes while two active ones share an ID.
<!-- SECTION:FINAL_SUMMARY:END -->
