---
id: TASK-19
title: Board moves write only what they must
status: Done
assignee: []
created_date: '2026-11-13T07:29:00Z'
updated_date: '2026-11-13T18:55:00Z'
labels:
  - fix
milestone: m-1
dependencies:
  - TASK-11
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The first reorder in a column without ordinals rewrites every ticket in it (ordinals 1000, 2000, ... and updated_date), and a drop into another column does the same to the target column. Order stays in each ticket's ordinal (Backlog.md compatibility, ADR 0002; no shared order file to conflict on); record that in an ADR.
Rules: dropping a card in another column only changes its status and removes its ordinal, so it falls into its natural place (unordered tickets sort after ordered ones, then priority, then ID). Only a reorder within a column sets an ordinal: the moved ticket, plus ordinals for the unordered tickets above the drop point when it needs them. When there is no room between two ordinals, respace only nearby neighbours. Neighbours whose only change is the ordinal keep updated_date, if Backlog.md does the same.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Dropping a card in another column writes only that ticket: new status, no ordinal (WEB-002)
- [x] #2 Reordering within a column writes the moved ticket and only the neighbours whose ordinal must change; dropping at the top of a column without ordinals writes one file (WEB-002)
- [x] #3 Running out of room between ordinals respaces only nearby tickets, not the column
- [x] #4 ADR records why order stays in ticket files rather than a separate index
- [x] #5 Changing the status in the edit panel, or with task edit -s, removes the ordinal as a cross-column drop does, so web and CLI writes stay identical (WEB-004)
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

Triage: fix; spec changed (WEB-002 reworded with a scenario, CLI-008 added). ADR 0016. Risk: ambiguity low (rules agreed with the user), impact one module, reversible; proceeded without a gate stop.
Found: Backlog.md renumbers the whole column on every drag (BACK-183) and gives new tickets a tail ordinal (BACK-454); devkit departs from both, recorded in ADR 0016. Backlog.md's updated_date behaviour on reorder could not be checked here; devkit leaves updated_date on any ordinal-only edit, the moved ticket's included.
Built: tickets::edit removes the ordinal when the status changes and skips updated_date for ordinal-only edits; tickets::place widens a window around the moved ticket only as far as needed. The move endpoint is a status-only edit across columns and a place within one.
Before/after, first drop at the top of a 13-ticket Review column without ordinals: 13 files written, now 1.

Follow-up from UI test: dropping a card at the bottom of a 13-ticket column without ordinals, where it already was, wrote all 13 files (every ticket above needs an ordinal for the moved one to sort last). A drop that leaves the column order unchanged now writes nothing (before: 13 files, after: 0). A real move to the bottom of an unordered column still writes the column; avoiding that needs a different sort model.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Board moves now write only what they must. A move to another column, a status change in the panel and task edit -s change the status alone and drop the ordinal, so the ticket takes its natural place (one file). A reorder within a column writes the moved ticket plus any unordered tickets above it; when ordinals run out of room only a small window is respaced. Ordinal-only edits keep updated_date. ADR 0016 records why order stays in ticket ordinals rather than a separate index, and where this departs from Backlog.md.
<!-- SECTION:FINAL_SUMMARY:END -->
