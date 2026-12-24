---
id: TASK-10
title: Schema version and migration framework
status: Done
assignee: []
created_date: '2026-11-12 15:40'
updated_date: '2026-11-14T19:00:00Z'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-1
priority: high
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Schema integer in devkit.toml, write refusal for newer repositories, ordered migrations with shape recognisers, migrate and --dry-run, and the outdated-shape check rule. Ship with one test migration to prove the mechanism.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An older binary refuses writes on a newer-schema repository and still lists tickets (MIGR-002)
- [x] #2 Running the test migration twice changes nothing the second time (MIGR-003)
- [x] #3 migrate commits with a Migration: trailer; --dry-run prints the diff and writes nothing (MIGR-004)
- [x] #4 A file in the old shape merged into a current repository is flagged by check and fixed by migrate (MIGR-005, CHECK-010)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: MIGR-001..005, CHECK-010
Risk: ambiguity low, impact low, reversibility easy, UI none

Design: docs/design/migrations.md. A migration is one rewrite fn (recogniser and rewrite together; None = not the old shape). The binary ships no real migration yet (MIGRATIONS is empty, SCHEMA = 1); the test migration 0002-ticket-labels (tags: -> labels:) lives in crates/devkit-core/tests/migrate.rs and is passed in, since plan/apply/check take the migration list. Write refusal sits in Workspace::write/write_all, so CLI and web writes are all covered; migrate itself bypasses it after checking against its own list. Dry-run diff is one hunk per file (ponytail note in migrate.rs).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
devkit migrate [--dry-run] applies every migration to every item file, raises schema in devkit.toml (comments kept) and commits exactly the changed files with a Migration: trailer; --dry-run prints a unified diff. Writes are refused on repositories declaring a newer schema, while reads keep working. check reports files in an old shape as CHECK-010 naming the migration.
<!-- SECTION:FINAL_SUMMARY:END -->
