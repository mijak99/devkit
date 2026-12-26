---
id: TASK-93
title: Make the README explain devkit to new visitors
status: To Do
assignee: []
created_date: '2026-12-26T12:29:00Z'
updated_date: '2026-12-26T12:48:00Z'
labels:
  - docs
dependencies: []
release: 0.3.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The GitHub repository is already public, but its README assumes the reader knows devkit: it opens with one dense paragraph and goes straight to configuration. Someone arriving from GitHub should understand what devkit is for, what it can do and how work flows through it, and be able to try it. This is an overview; detailed user documentation comes later and is out of scope.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The README opens with what devkit is, who it is for and the problem it solves, understandable without reading other files
- [ ] #2 It outlines the overall workflow, from ticket through triage, spec, design, ADR, implementation and review to release, and how the items are traced to each other
- [ ] #3 It lists the main features briefly: tickets, specs, ADRs and design documents, trace and matrix, check, releases, the web and terminal boards, and the agent skills
- [ ] #4 A quick start takes a new user from installing devkit to a first ticket in their own repository, and its commands work as written
- [ ] #5 Everything described exists in the current devkit, and details link to the existing docs instead of being repeated
- [ ] #6 A LICENSE file holds the MIT license that Cargo.toml already declares, and the README names it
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
Triage: docs, no spec. Risk: ambiguity low, impact radius low, reversibility easy, UI impact none.
<!-- SECTION:NOTES:END -->
