---
id: TASK-112
title: New Plan/release defaults
status: Review
assignee: []
created_date: '2026-12-26T18:05:00Z'
updated_date: '2026-12-26T20:16:00Z'
labels:
  - feat
dependencies: []
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
WHEN IN Planning/Release/New release the kit has a placeholder text saying ´0.2.0´

The placeholder text should say 'e.g. 0.2.0', but the field should also have a pre-filled default value with the recommended next version.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 When empty, the placeholder text shows an example, clearly marking is as such
- [x] #2 The default value of the release name is prefilled with suggested next version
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
Implemented in c7fd676. Independent review: findings fixed. The version comes from core (REL-021), so the terminal board offers the same one.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
New release and Promote to release are filled with the next version to plan; an emptied field shows e.g. 0.2.0.
<!-- SECTION:FINAL_SUMMARY:END -->
