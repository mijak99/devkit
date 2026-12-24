---
id: TASK-37
title: init should create a default devkit.toml
status: Done
assignee: []
created_date: '2026-11-14T22:30:00Z'
updated_date: '2026-11-16T08:00:00Z'
labels:
  - feat
milestone: m-1
dependencies: []
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
devkit init only writes the devkit block into AGENTS.md and CLAUDE.md. In a repository without a devkit.toml it should also write a default one, so adopting devkit on an existing Backlog.md project needs no hand-written config. An existing devkit.toml is never touched, so running init again changes nothing.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 init writes a default devkit.toml in the repository root when none exists
- [x] #2 The default sets schema to this binary's schema, the flow profile, and one system named after the folder with path "."
- [x] #3 An existing devkit.toml is left untouched
- [x] #4 Running init twice changes nothing the second time
- [x] #5 docs/specs/cli.md and docs/design/cli.md describe the new behaviour (design currently says init runs without a devkit.toml)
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
init now writes devkit.toml first (schema = migrate::SCHEMA, profile flow@1, one system named after the folder, non-[A-Za-z0-9_] characters replaced by '-', or 'project' for an empty name) and reports 'devkit.toml: created|unchanged'. An existing file is never read or modified. Spec AGENT-005 added; design cli.md updated. Root is the working directory when no devkit.toml is found above it, so run init at the project root.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
devkit init creates a default devkit.toml when none exists and leaves an existing one alone. Covered by AGENT-005 and a CLI test that opens the generated config; fmt, clippy, tests and devkit check pass (one pre-existing SYS-003 warning).
<!-- SECTION:FINAL_SUMMARY:END -->
