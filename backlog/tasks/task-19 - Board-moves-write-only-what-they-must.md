---
id: TASK-19
title: Board moves write only what they must
status: To Do
assignee: []
created_date: '2026-11-13T07:29:00Z'
updated_date: '2026-11-13T07:36:00Z'
labels:
  - fix
milestone: m-1
dependencies:
  - TASK-11
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The first reorder in a column without ordinals rewrites every ticket in it (ordinals 1000, 2000, ... and updated_date), and a drop into another column does the same to the target column. Order stays in each ticket's ordinal (Backlog.md compatibility, ADR 0002; no shared order file to conflict on); record that in an ADR.
Rules: dropping a card in another column only changes its status and removes its ordinal, so it falls into its natural place (unordered tickets sort after ordered ones, then priority, then ID). Only a reorder within a column sets an ordinal: the moved ticket, plus ordinals for the unordered tickets above the drop point when it needs them. When there is no room between two ordinals, respace only nearby neighbours. Neighbours whose only change is the ordinal keep updated_date, if Backlog.md does the same.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Dropping a card in another column writes only that ticket: new status, no ordinal (WEB-002)
- [ ] #2 Reordering within a column writes the moved ticket and only the neighbours whose ordinal must change; dropping at the top of a column without ordinals writes one file (WEB-002)
- [ ] #3 Running out of room between ordinals respaces only nearby tickets, not the column
- [ ] #4 ADR records why order stays in ticket files rather than a separate index
- [ ] #5 Changing the status in the edit panel, or with task edit -s, removes the ordinal as a cross-column drop does, so web and CLI writes stay identical (WEB-004)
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
Agreed with the user: a status change from the panel is a status-only move like a cross-column drop; since panel and CLI share tickets::edit, task edit -s does the same.
<!-- SECTION:NOTES:END -->
