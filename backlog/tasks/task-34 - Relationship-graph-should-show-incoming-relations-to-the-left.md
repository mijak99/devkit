---
id: TASK-34
title: Relationship graph should show incoming relations to the left
status: Done
assignee: []
created_date: '2026-11-14T20:13:00Z'
updated_date: '2026-12-09T19:18:00Z'
labels:
  - feat
milestone: m-1
dependencies: []
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Today, all relations are shown in the relationship diagram to the right of the current item. 

After this change, items from which there are incoming relations (blocked by, etv) are placed to the left of the item, the current item is in the center, and the items to which there are outgoing relations (blocks, etc) remain to the right.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Items with relations to the item are placed to its left
- [x] #2 Items the item relates to are placed to its right, the item in the middle
- [x] #3 Each arrow reads from its source to its target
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
Triage: feat; spec change to WEB-014 (arrow direction and labels); UI impact adjust (web-ux.md updated). No ADR: layout only, inside ADR 0020.
Incoming relations are drawn as arrows from the related item into the item, labelled with the relation type's own name (TASK-25 blocks, a commit implements), so each arrow reads source to target. WEB-014 used to say every edge carries the name the Relations list shows; that cannot read right on an arrow pointing at the item, so the spec now says arrows follow the relation's direction and carry its type name. flowchart LR ranks sources first, which puts incoming ends left and outgoing ones right. A link is incoming when its other end is not its relation's to.
Checked in headless Chrome on TASK-28: TASK-25 (blocks) and the commit (implements) on the left, the changed specs and docs on the right.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The relation graph puts the item in the middle: items with relations to it on the left, with arrows into it named by the relation type (TASK-25 blocks), and items it relates to on the right (WEB-014).
<!-- SECTION:FINAL_SUMMARY:END -->
