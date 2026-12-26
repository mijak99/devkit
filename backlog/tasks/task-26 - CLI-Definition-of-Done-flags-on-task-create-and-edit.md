---
id: TASK-26
title: 'CLI: Definition of Done flags on task create and edit'
status: In Progress
assignee: []
created_date: '2026-11-14T17:27:00Z'
updated_date: '2026-12-26T18:35:00Z'
labels:
  - feat
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Tickets carry a Definition of Done checklist (between DOD:BEGIN and DOD:END), and devkit reads and prints it, but no command changes it, so a ticket can reach Done with every DoD box unticked. Backlog.md 1.55.3 has --dod (add, on create and edit), --remove-dod, --check-dod and --uncheck-dod by index; devkit should take the same flags and write the same bytes. Golden files come from running Backlog.md 1.55.3 in a scratch repository, never on this backlog.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 task create and task edit take --dod <item>, repeatable, adding Definition of Done items
- [ ] #2 task edit takes --check-dod, --uncheck-dod and --remove-dod <index>, repeatable
- [ ] #3 Each flag writes the same file content as Backlog.md's flag of the same name, covered by a golden test
- [ ] #4 An index that names no item is an error and nothing is written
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
Spec: CLI-015. Golden files recorded from Backlog.md 1.55.3 in a scratch repository. Two shared differences found and closed for acceptance criteria too: the section goes with its last item, and a blank item adds nothing. flow-deliver now says to tick the items that hold.
<!-- SECTION:NOTES:END -->
