---
id: TASK-60
title: 'task edit: remove an acceptance criterion'
status: Done
assignee: []
created_date: '2026-11-23T15:16:00Z'
updated_date: '2026-12-09T19:18:00Z'
labels:
  - feat
milestone: m-1
dependencies: []
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
task edit can add (--ac), check and uncheck acceptance criteria but not delete one; a mistaken or obsolete criterion cannot be removed through the CLI. Add --remove-ac n (comma-separated or repeated) in devkit-core's ticket edit so every UI can use it; remaining criteria are renumbered.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 task edit --remove-ac n deletes criterion n and renumbers the criteria after it
- [x] #2 Several --remove-ac numbers refer to the numbering before the edit
- [x] #3 An unknown number is an error and nothing is written
- [x] #4 Spec CLI-011 and the CLI design describe it, and tests name CLI-011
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
Core: Body::remove_items + TicketEdit.remove_ac; CLI --remove-ac; web reader gets a × button (TUI only views criteria). Edit order is now check/uncheck, remove, add, so every number means the pre-edit numbering. Behaviour change: --ac X --check-ac <new number> in one edit no longer works; the new criterion exists only after the edit.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
task edit --remove-ac n[,m] deletes criteria and renumbers the rest from 1; an unknown number errors with nothing written. Same removal in core (used by the web API) and a × button in the web reader. Review findings fixed: #hashtag text corruption, gap numbering, add-before-remove. Follow-ups: --ac then --check-ac of the new item in a single edit no longer works; TUI has no AC editing at all.
<!-- SECTION:FINAL_SUMMARY:END -->
