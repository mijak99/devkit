---
id: TASK-48
title: Refactor Release planning and versions
status: To Do
assignee: []
created_date: '2026-11-16T08:02:00Z'
updated_date: '2026-11-29T18:00:00Z'
labels: []
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The current setup is not clear how it works. What's a version, what's a milestone? Why do I need to provide a version when I look at a release view? Fix and/or clarify.
Suggested principle: A sprint (numbered sequentially) always ends with a (semver) release. 

A separate view (sprint planning) to change / monitor the scope of a sprint. Selector for sprints/versions. And an option to create a new version. A board can filter on a release/sprint (existing?). 

Making a release is initiated from the sprint planning/monitoring page. Review release page, make the release, and release notes. The final semver is decided here.

Support for git tagging?
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
