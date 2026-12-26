---
id: TASK-26
title: 'CLI: Definition of Done flags on task create and edit'
status: Review
assignee: []
created_date: '2026-11-14T17:27:00Z'
updated_date: '2026-12-26T21:46:00Z'
labels:
  - feat
dependencies: []
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Tickets carry a Definition of Done checklist (between DOD:BEGIN and DOD:END), and devkit reads and prints it, but no command changes it, so a ticket can reach Done with every DoD box unticked. Backlog.md 1.55.3 has --dod (add, on create and edit), --remove-dod, --check-dod and --uncheck-dod by index; devkit should take the same flags and write the same bytes. Golden files come from running Backlog.md 1.55.3 in a scratch repository, never on this backlog.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 task create and task edit take --dod <item>, repeatable, adding Definition of Done items
- [x] #2 task edit takes --check-dod, --uncheck-dod and --remove-dod <index>, repeatable
- [x] #3 Each flag writes the same file content as Backlog.md's flag of the same name, covered by a golden test
- [x] #4 An index that names no item is an error and nothing is written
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
Spec: CLI-015. Golden files recorded from Backlog.md 1.55.3 in a scratch repository. Two shared differences found and closed for acceptance criteria too: the section goes with its last item, and a blank item adds nothing. flow-deliver now says to tick the items that hold.

Implemented in 8a14685. Independent review: one blocker (a panic when removing from a checklist of ten or more items without markers) fixed with a test, a golden added for a Definition of Done that ends the file, spec wording for blank criteria. Adding and removing Definition of Done items in the web and terminal UIs is added to TASK-27 and TASK-77 (ADR 0033).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
task create and task edit take --dod; task edit takes --check-dod, --uncheck-dod and --remove-dod, byte-equal to Backlog.md 1.55.3 by golden test.
<!-- SECTION:FINAL_SUMMARY:END -->
