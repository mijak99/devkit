---
id: TASK-9
title: Releases
status: Done
assignee: []
created_date: '2026-11-12 15:40'
updated_date: '2026-11-13T18:55:00Z'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-8
priority: medium
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Tag patterns per system, planned content from milestones, shipped content from commits in the tag range, notes, diff, and reading composite release files.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 release notes groups shipped tickets by class label with their requirements (REL-004)
- [x] #2 release diff lists planned-not-shipped and shipped-not-planned (REL-005)
- [x] #3 Only commits touching the system's paths count towards its release (REL-003)
- [x] #4 A composite release file is displayed and never validated (REL-006)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: REL-001..006
Risk: ambiguity low, impact low, reversibility easy, UI none

Decisions: a release's milestone is matched by ID or title against the version or the tag; --milestone names it otherwise (this repo's MVP milestone is m-1, not a version). Composite releases are releases/<name>.toml with system = version lines, shown with each system's tag. Previous release = highest tag under the system's pattern below the version, compared part by part. REL-002 and REL-006 text say so.
Shipped requirements per ticket: those its commits name, plus (GIT-005) the requirement sections its commits changed. Early planning commits here named several tickets and rewrote every spec, so their notes list long requirement sets; that is the data, not a fault.
On this repo: release notes devkit 0.1.0 runs to HEAD (no tag yet); release diff with --milestone m-1 lists the web tickets and TASK-15 as planned, not shipped.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
devkit release notes|diff <system> <version> and release show <system> <name>: tag ranges per system pattern, only commits touching the system's files, shipped tickets by class label with their requirements, planned versus shipped from the milestone, composite release files shown unvalidated; plain and JSON.
<!-- SECTION:FINAL_SUMMARY:END -->
