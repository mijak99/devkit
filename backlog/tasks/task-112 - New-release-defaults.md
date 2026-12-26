---
id: TASK-112
title: New Plan/release defaults
status: In Progress
assignee: []
created_date: '2026-12-26T18:05:00Z'
updated_date: '2026-12-26T20:06:00Z'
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
- [ ] #1 When empty, the placeholder text shows an example, clearly marking is as such
- [ ] #2 The default value of the release name is prefilled with suggested next version
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
