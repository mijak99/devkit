---
id: TASK-116
title: The Unreleased release page takes 7 seconds to load in a repository with a long history
status: Review
assignee: []
created_date: '2026-12-28T11:16:00Z'
updated_date: '2026-12-28T12:50:00Z'
labels:
  - perf
milestone: m-1
dependencies: []
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Finding which requirements the commits changed (Workspace::changed_documents) runs git twice for every spec file of every commit. In go2town (1650 commits, no tags) GET /api/release/go2town/- takes about 7 s, and the page of a planned release works it out twice. The history behind item pages, trace and the graph uses the same code.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The Unreleased page and a planned release page each load in under two seconds in go2town
- [x] #2 Release notes and the relations from history are the same as before (REL-003, GIT-005)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 tests selected by flow-deliver pass
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Measured on a clone of go2town (1650 commits, no tags), debug builds, before and after: Unreleased 7.35 s / 0.42 s, planned release 0.2.0 13.13 s / 0.92 s, ticket page about 7.4 s / 0.46 s, matrix ticket to requirement 8.66 s / 2.01 s. JSON of all these pages is identical before and after, in go2town and devkit. Full suite run: 321 passed; fmt and clippy clean. Independent review (wide) found two blockers (folder pathspecs read everything below a spec folder; quoted file names were skipped) and an unreadable object failing the whole read; all fixed and re-reviewed clean. Left as is: diff-tree does not follow a personal diff.algorithm setting, so links could differ at the margin for someone who sets one.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Workspace::changed_documents reads the changes of all commits at once through git::file_changes instead of running git twice per spec file per commit. The release pages, item pages, trace, matrix and graph all get faster. No behaviour or spec change. Follow-up candidate: the page of a planned release still works out the unreleased release twice (plan_review in devkit-web), which now costs about 0.4 s in go2town.
<!-- SECTION:FINAL_SUMMARY:END -->
