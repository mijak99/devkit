# 0007. Migrations recognise file shapes
Status: Accepted
Date: 2026-11-12
Ticket: TASK-10
Specs: MIGR-001, MIGR-003, MIGR-005, CHECK-010

## Context
File formats will change. A repository-wide version alone misses files in an old shape that arrive by merging long-lived branches. Stamping a version into every file adds noise to every file, including flow documents with no frontmatter.

## Decision
`devkit.toml` holds one `schema` integer. Each migration recognises the older shape of a file and rewrites it, idempotently. `check` runs every recogniser, so stale files are found whatever the declared schema.

## Alternatives
- Per-file version stamps: exact, but noisy and impossible in files without frontmatter.
- Repository version only: misses merged stragglers.

## Consequences
- Every format change must come with a recogniser and golden before/after fixtures.
