---
capability: Schema and migration
code: MIGR
---
# Schema and migration

Purpose: let the file formats change while repositories, branches and older binaries keep working.

## Requirements

### MIGR-001: Repository schema
Status: approved
`devkit.toml` SHALL declare the repository's schema version as an integer `schema`.

### MIGR-002: Newer repository
Status: approved
A binary that supports a lower schema than the repository declares SHALL refuse every write and state the required version. It SHALL still serve read commands where it can parse the files.

### MIGR-003: Migrations
Status: approved
Each schema change SHALL ship as a numbered migration that recognises files in the older shape and rewrites them. Running a migration on already-migrated files SHALL change nothing.

### MIGR-004: Migrate command
Status: approved
`migrate` SHALL apply pending migrations in order, raise `schema`, and commit the result with a `Migration:` trailer naming each migration applied. `migrate --dry-run` SHALL show the changes and write nothing.

### MIGR-005: Files from older branches
Status: approved
`migrate` SHALL also rewrite files in an older shape when the repository's `schema` is already current, so files merged from older branches can be brought up to date.
