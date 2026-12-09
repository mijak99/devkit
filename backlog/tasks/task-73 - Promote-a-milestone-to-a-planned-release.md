---
id: TASK-73
title: Promote a milestone to a planned release
status: In Progress
assignee: []
created_date: '2026-12-09T19:36:00Z'
updated_date: '2026-12-09T20:03:00Z'
labels:
  - feat
dependencies:
  - TASK-71
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A milestone can become a planned release (ADR 0026, proposed): Promote to release on a milestone in Planning, and release plan <system> <version> --from-milestone <id>. It asks for the version (the milestone's title is not used as one), creates the plan with the milestone's description as its goal, and gives release: <version> to the milestone's active and completed tickets that have no release yet; it refuses, naming them, when a ticket is already planned in a release that is not tagged yet. It is a one-time copy with no lasting link: the milestone stays (closing it is its own action, TASK-69), the tickets keep their milestone, and nothing correlates the two afterwards. The plan page flags planned done tickets with no commits since the last tag, which catches work that shipped earlier.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
