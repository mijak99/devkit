---
id: TASK-36
title: migrate should not commit unconditionally
status: To Do
assignee: []
created_date: '2026-11-14T22:27:00Z'
updated_date: '2026-11-14T22:27:00Z'
labels: []
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A migration can go wrong. Commit should be a choice by the user.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
