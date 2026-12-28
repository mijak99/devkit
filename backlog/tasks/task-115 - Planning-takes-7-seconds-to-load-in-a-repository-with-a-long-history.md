---
id: TASK-115
title: Planning takes 7 seconds to load in a repository with a long history
status: Review
assignee: []
created_date: '2026-12-28T08:47:00Z'
updated_date: '2026-12-28T12:50:00Z'
labels:
  - perf
milestone: m-1
dependencies: []
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Moving a ticket from "No release" to a release in the web UI took 10-15 s in go2town (1650 commits, no tags). Each load of the planning view works out the tickets and requirements of every unreleased commit, with git calls per commit, only to offer the next version.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The planning view loads in under a second in go2town
- [x] #2 The version offered is the same as before (REL-013, REL-021)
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
Measured on a clone of go2town (1650 commits, no tags), debug build: GET /api/planning 6.9-7.4 s before, 0.41 s after; the ticket write took 0.14 s after the change. Tests run: devkit-core, devkit-tui, devkit-web; fmt and clippy clean. Independent review: no blockers, no should-fix.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The next version is worked out from commit messages alone (releases::suggested), so planning no longer resolves tickets and requirements for every unreleased commit. Follow-up candidates: the Unreleased release page still takes about 7 s in go2town, because changed_documents runs git twice per spec file per commit; plan_review in devkit-web works out the unreleased release twice, so a planned release page should cost about double that.
<!-- SECTION:FINAL_SUMMARY:END -->
