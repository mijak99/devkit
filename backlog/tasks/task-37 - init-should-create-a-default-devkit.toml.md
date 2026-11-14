---
id: TASK-37
title: init should create a default devkit.toml
status: To Do
assignee: []
created_date: '2026-11-14T22:30:00Z'
updated_date: '2026-11-14T22:30:00Z'
labels: []
milestone: m-1
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
devkit init only writes the devkit block into AGENTS.md and CLAUDE.md. In a repository without a devkit.toml it should also write a default one, so adopting devkit on an existing Backlog.md project needs no hand-written config. An existing devkit.toml is never touched, so running init again changes nothing.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 init writes a default devkit.toml in the repository root when none exists
- [ ] #2 The default sets schema to this binary's schema, the flow profile, and one system named after the folder with path "."
- [ ] #3 An existing devkit.toml is left untouched
- [ ] #4 Running init twice changes nothing the second time
- [ ] #5 docs/specs/cli.md and docs/design/cli.md describe the new behaviour (design currently says init runs without a devkit.toml)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
