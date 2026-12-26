---
id: TASK-27
title: 'Web: tick checklist items on ticket pages'
status: In Progress
assignee: []
created_date: '2026-11-14T17:27:00Z'
updated_date: '2026-12-26T18:42:00Z'
labels:
  - feat
dependencies:
  - TASK-26
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A ticket's page shows its Acceptance Criteria and Definition of Done checklists as read-only boxes (WEB-010). Let the user tick and untick them there. A click writes through the core, like the task edit --check-ac/--uncheck-ac and --check-dod/--uncheck-dod flags (WEB-004), and only touches that one box. Depends on TASK-26 for the DoD operations in core.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 On a ticket's page, clicking an Acceptance Criteria or Definition of Done box ticks or unticks it
- [ ] #2 The file gets the same content as task edit --check-ac/--uncheck-ac or --check-dod/--uncheck-dod would write for that index
- [ ] #3 A click on a ticket changed on disk since the page loaded is refused without writing, and the page refreshes
- [ ] #4 Checkboxes elsewhere in the text, and on non-ticket items, stay read-only
- [ ] #5 Definition of Done items can be added and removed, as --dod and --remove-dod do (ADR 0033)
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
Decision 2026-12-11: the terminal board does not get ticking in this ticket; follow-up ticket for it.

Spec: WEB-019. The reader already ticked, added and removed acceptance criteria; the same component now serves the Definition of Done. Changed for both: a click refused because the file changed refreshes the list instead of offering "Keep mine", since the number may mean another item. The browser test waits for the board instead of a fixed time.
<!-- SECTION:NOTES:END -->
