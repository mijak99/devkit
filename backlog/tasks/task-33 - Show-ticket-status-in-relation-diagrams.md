---
id: TASK-33
title: Show ticket status in relation diagrams
status: Done
assignee: []
created_date: '2026-11-14T20:05:00Z'
updated_date: '2026-12-09T19:18:00Z'
labels:
  - feat
milestone: m-1
dependencies: []
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Today when looking at a relation diagram in an item, an item can be shown as "blocked by" a ticket. The blocking ticket shows no status, so the reader can not discern if the ticket is actually blocked or not.

When showing a relation diagram the status of related tasks should be visible (icon or badge is good).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A ticket node in the relation graph shows its status
- [x] #2 A ticket in its system's last status is marked as done
- [x] #3 Status text from files cannot change the diagram or carry markup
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
Triage: feat; spec needed (extends WEB-014); UI impact adjust (web-ux.md updated, no new UX doc). Fits ADR 0020: the status is file text escaped like titles, so no new ADR.
graph.rs gives a ticket node a second line [status] after a <br> the server writes itself; file text stays entity codes, so a <br> in a title shows as text (checked). A ticket in its system's last configured status (planning's notion of done) gets class done: green 3px border.
Checked in headless Chrome against devkit serve on TASK-28 (blocked by TASK-25, Done): status lines and green borders show in light and dark, 14 links in the two renderings.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Relation graph ticket nodes show their status beneath the title and done tickets (the system's last status) get a green border, so a blocker that is already done is visible (WEB-014). Status is escaped like titles.
<!-- SECTION:FINAL_SUMMARY:END -->
