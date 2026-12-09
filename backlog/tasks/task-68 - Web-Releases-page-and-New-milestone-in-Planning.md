---
id: TASK-68
title: Web Releases page, and New milestone in Planning
status: In Progress
assignee: []
created_date: '2026-11-29T18:35:00Z'
updated_date: '2026-12-09T19:02:00Z'
labels:
  - feat
dependencies:
  - TASK-48
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Releases get their own rail entry: Unreleased (the default, no version to enter), past releases chosen from a list, and the release action (review contents, choose the version, edit the notes, release), with the same behaviour as the CLI.

The version and milestone form and the milestone columns' Release view links are removed. Planning keeps its milestone columns, progress and drag-to-assign, and gains New milestone. The board's milestone filter stays.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
