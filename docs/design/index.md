# Index and graph queries
Specs: CLI-005, TRACE-001, TRACE-002, TRACE-003

How `devkit-index` keeps opening a workspace fast, and how `trace` and `matrix` walk the relations.

## Opening through the index

Core opens a workspace in three steps ([workspace.md](workspace.md)): `sources` lists the files to read with their modification time and size, from directory entries alone; `parse` turns one file into a `FileRecord` that depends on no other file; `assemble` joins the records and resolves references. The index caches the middle step.

`devkit_index::open` lists the sources, loads every row of `.devkit/index.db` in one query, and reuses a row's record when its file's modification time and size are unchanged. Other files are parsed, their records written back in one transaction, and rows for files that are gone deleted. Nothing is written when nothing changed.

| Table | Holds |
|---|---|
| `meta` | `stamp`: record format, binary version and a hash of `devkit.toml` |
| `files` | per file: `system<TAB>path` key, modification time (ns), size, record as JSON |

A stamp that differs from the stored one empties `files`, so a new binary or configuration never reads records made under another. If the index cannot be opened or written (a read-only folder, a lock held too long), every file is parsed and a warning names the reason; the workspace is the same either way. Deleting `.devkit/` is always safe.

Every command opens through the index. `task list` takes ticket fields from the discovered items (`Item::ticket`), so with a current index it reads no ticket file; `task <id>` reads the one file it shows.

## Trace

`trace <ref> --depth N` starts at one item and follows its relations depth-first, outgoing and incoming separately. A chain keeps its direction: from an item reached by an outgoing relation only outgoing relations are followed, and the same for incoming. An item already reached in that direction is listed again but not expanded. Each step records its depth, direction, the relation's name as seen from the item it starts at, its target (an item or a missing reference) and the step that reached its start.

`<ref>` is an ID as `task` takes it, `system:ID`, or an item's file path. `trace` and `matrix` add the git history before walking, so commits appear with their `implements` relations and tickets with the `changes` relations their commits give them ([commits.md](commits.md)).

## Matrix

`matrix <from> <to>` lists every item of the `from` kind with each item of the `to` kind it reaches, by a breadth-first search per direction that stops at `to` items, so each target is reported once with a shortest path. A source with no target is a gap. `future` requirements are left out at both ends unless `--future` is given.

Keeping one direction is what makes the answers meaningful: a requirement reaches the tests that verify it, and the tests of requirements that refine it, but not the tests of every requirement sharing an ADR with it.

## Output

`--plain` (default), `--markdown` and `--json`, the last following `docs/schema/v1.json` (`kind: "trace"` and `"matrix"`). Items print as `ID Title`, as `system:ID Title` when the repository has more than one system.

## Where to look

- `crates/devkit-index/src/cache.rs`, `graph.rs`; `crates/devkit-cli/src/graph.rs`
- `crates/devkit-index/tests/index.rs`; `crates/devkit-cli/tests/cli.rs` (formats, index deletion, and the ignored 5,000-ticket timing test: `cargo test --release -p devkit-cli -- --ignored`)
