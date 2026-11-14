# Migrations
Specs: MIGR-001, MIGR-002, MIGR-003, MIGR-004, MIGR-005, CHECK-010

How file formats change without breaking repositories, older branches or older binaries ([ADR 0007](../adr/0007-shape-detected-migrations.md)).

## Schema

`devkit.toml` holds `schema`, an integer. A binary's own schema is `1 +` the number of migrations it ships (`migrate::SCHEMA`). Every write in core goes through `Workspace::write` or `write_all`, which refuse when the repository declares a higher schema, naming both numbers. Reading does not check the schema, so an older binary still lists and shows whatever it can parse.

## A migration

```rust
Migration { number: 2, name: "ticket-labels", rewrite }
```

`number` is the schema the migration brings files to; its ID is `0002-ticket-labels`. `rewrite(source, text)` is both the recogniser and the rewrite: it returns the file in the new shape, or `None` when the file is not in the old shape. It must return `None` for its own output, so running it again changes nothing. `source` says how discovery reads the file (Backlog.md kind, spec, ADR, design), so a migration only looks at the files it is about. Each migration ships with before and after fixtures.

## migrate

`migrate::plan` reads every item file (test files excepted) and runs every migration on it in order, each on the previous one's output, whatever `schema` says. Files merged from an older branch are therefore rewritten in a repository that is already current. When `schema` is below the binary's, `devkit.toml` gets the new number through `toml_edit`, keeping its comments and layout. The migrations applied are those that changed a file plus those above the declared schema.

`migrate --dry-run` prints the plan as a unified diff, one hunk per file, and writes nothing. `migrate` writes the plan with `write_all_failing_at`, all files or none, then stages and commits exactly those files:

```
chore: migrate to schema 2

Migration: 0002-ticket-labels
```

Outside a git repository the files are written and nothing is committed. The `Migration:` trailer exempts the commit from CHECK-004, so a migration may rewrite accepted ADRs.

## check

CHECK-010 runs the same recognisers through `migrate::outdated` and reports each file in an old shape as an error naming the first migration that applies to it.

## Where to look

- `crates/devkit-core/src/migrate.rs`
- `crates/devkit-core/tests/migrate.rs` (a test migration proves the mechanism)
