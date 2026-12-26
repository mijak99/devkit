---
id: TASK-58
title: 'TUI: search results across tickets, requirements, ADRs and design'
status: In Progress
assignee: []
created_date: '2026-11-22T19:09:00Z'
updated_date: '2026-12-26T18:58:00Z'
labels:
  - feat
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The board's / search narrows tickets only, so a requirement, ADR or design doc named in a ticket (e.g. WEB-006) cannot be found or opened from the terminal board. Add a results list over every searchable kind (devkit_core::search, same matching as CLI-009) that shows the chosen item's text. Also consider matching an ID without its dash (WEB006).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A search from the terminal board lists tickets, requirements, ADRs and design docs, the item named by the words first
- [ ] #2 Choosing a result shows that item's text
- [ ] #3 TUI spec updated (TUI-006) and covered by a test
- [ ] #4 A word written as an ID without its dash (WEB006) finds that ID; the matching lives in devkit-core search, so CLI, web and terminal agree, and CLI-009 says so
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
Spec: TUI-014 (a separate list; TUI-006 keeps the board's narrowing search) and CLI-009 (ID without its dash; the item named by the query first, in every UI). Key F.
<!-- SECTION:NOTES:END -->
