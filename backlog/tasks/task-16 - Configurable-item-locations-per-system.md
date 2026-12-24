---
id: TASK-16
title: Configurable item locations per system
status: Done
assignee: []
created_date: '2026-11-12T17:03:00Z'
updated_date: '2026-11-14T19:08:00Z'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-2
priority: medium
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Let each system in devkit.toml set where its tickets (the Backlog.md folder), specs, ADRs and design documents live, relative to the system's path, with the current fixed locations as defaults. Discovery (TASK-2) reads the configured locations.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A system with backlog, specs, adr and design paths set in devkit.toml is discovered from those paths (STORE-007)
- [x] #2 A system without them uses backlog/, docs/specs/, docs/adr/ and docs/design/ (STORE-007)
- [x] #3 A configured location outside the repository is rejected with the system and key named (STORE-007)
- [x] #4 A file in a system's configured location belongs to that system even when the location is outside the system's folder; nested locations go to the deepest (SYS-002)
- [x] #5 Two systems configuring the same location for the same kind is rejected (ADR 0013)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 cargo test passes
- [x] #2 cargo clippy -- -D warnings passes
- [x] #3 cargo fmt --check passes
- [x] #4 devkit check passes once TASK-6 has landed
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: STORE-007, SYS-002
Risk: ambiguity low, impact low, reversibility easy, UI none

Locations are stored root-relative on SystemDecl.locations; `..` may leave the system folder but not the repository. system_of(path) prefers the deepest item location, then the deepest system path, so commits, renumber and check scoping follow SYS-002 too. Tests: config.rs item_locations, tests/workspace.rs configured_locations_decide_discovery_and_ownership.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
devkit.toml systems take backlog, specs, adr and design keys (defaults backlog/, docs/specs/, docs/adr/, docs/design/). Discovery, ticket writes, config.yml and design IDs use them; ownership is by deepest configured location per kind; out-of-repo and shared locations are rejected naming the system and key.
<!-- SECTION:FINAL_SUMMARY:END -->
