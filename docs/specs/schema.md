---
capability: Schema and migration
code: SCH
---
# Schema and migration

Purpose: let the file formats change while repositories, branches and older binaries keep working.

## Requirements

### SCH-001: Repository schema
Ticket: TASK-10 · Status: active
`devkit.toml` SHALL declare the repository's schema version as an integer `schema`.

### SCH-002: Newer repository
Ticket: TASK-10 · Status: active
A binary that supports a lower schema than the repository declares SHALL refuse every write and state the required version. It SHALL still serve read commands where it can parse the files.

### SCH-003: Migrations
Ticket: TASK-10 · Status: active
Each schema change SHALL ship as a numbered migration that recognises files in the older shape and rewrites them. Running a migration on already-migrated files SHALL change nothing.

### SCH-004: Migrate command
Ticket: TASK-10 · Status: active
`migrate` SHALL apply pending migrations in order and raise `schema`. `migrate --dry-run` SHALL show the changes and write nothing.

### SCH-005: Files from older branches
Ticket: TASK-10 · Status: active
`migrate` SHALL also rewrite files in an older shape when the repository's `schema` is already current, so files merged from older branches can be brought up to date.
