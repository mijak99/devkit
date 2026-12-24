# Relations
Specs: LINK-001, LINK-002, LINK-003, LINK-004, LINK-005, LINK-006, LINK-007

How core collects typed relations between items while opening a workspace, and how they are read from either end.

## Types

`Config::relations` holds the default table with each `[[relation]]` from `devkit.toml` applied: a configured type is added, and one named like a default takes that default's place.

```toml
[[relation]]
name = "mitigates"
reverse = "mitigated by"
from = ["ticket"]
to = ["requirement"]
```

Kinds are `ticket`, `draft`, `milestone`, `requirement`, `adr`, `design`, `commit`, `test` and `any`. Every name and reverse name is unique across types, a symmetric type such as `relates` excepted, so a name written anywhere identifies one type and one direction. `Config::relation(name)` returns the type and whether `name` was its name or its reverse. The allowed kinds are recorded, not enforced; `check` judges them.

## Model

A `Relation` is a type name, a `from` end, a `to` end, and the file and line declaring it. An end is `End::Item(index)` into `Workspace::items`, or `End::Missing(reference)` when a reference names no item. Relations are stored once, in the type's direction; `Workspace::links(item)` gives every relation touching an item, named by the type's name when the item is the source and by its reverse name when it is the target.

## Collection

Parsing a file records each declaration in its `FileRecord` as (declaring item, name as written, reference, line); assembling the workspace resolves them once every file's items are known.

| Source | Declares |
|---|---|
| ticket `dependencies` | `blocked by` each entry |
| ticket `parent_task_id` | `child` the parent |
| ticket `relations:` entries `<type> <ref>` | that type; the reference is the last word, so names may contain spaces |
| `Key: value` lines directly under a requirement heading or a document's `# Title` | the type the key names (`Specs` names `covers`), one per comma-separated reference |
| links in a design document to a file in an ADR folder | `cites` that ADR |

Header keys that name no type, such as `Status:` and `Date:`, are skipped. A `relations:` entry naming no type is a problem with file and line.

Assembling resolves each reference from the declaring item's system, as `Workspace::resolve` does, and orients the relation: a declaration by reverse name makes the declaring item the target. A reference that resolves to nothing but is a capability code (`STORE`, `worker:API`) stands for every requirement of that capability; anything else becomes `End::Missing`. An ambiguous reference links to every match, so `check` can report the duplicate.

## Links to ADRs

`relations::file_links` reads a design document's inline links with `pulldown-cmark`, the parser of the web and terminal boards, so code and images give none. Those naming an ADR file (`NNNN-title.md` directly in some system's ADR folder) become one `cites` relation each, at the line of the first link. The ADR is found by its path, not its number, so two ADRs sharing a number are told apart, and a link to a missing file is an `End::Missing` that `check` reports. Documents carry no separate list of ADRs ([ADR 0029](../adr/0029-no-hand-kept-adr-list.md)): `matrix adr design` shows which documents rest on which ADR, and lists as gaps the ADRs that reach no document, neither by a link nor through another item such as the ADR superseding them.

## Tests

Each system's `tests` patterns are expanded relative to its path: `*` within a segment, `**` across segments, a matched folder giving every file below it; a `**` does not enter `.git`, `.devkit`, `node_modules` or `target` ([ADR 0024](../adr/0024-change-check-off-the-key-thread.md)). Matched files owned by the system become `Kind::Test` items whose ID is their path. Parsing keeps each token that looks like `CODE-123` or `system:CODE-123` with the line of its first mention; assembling turns each one that resolves to a requirement into a `verifies` relation, so a test can name any system's requirement. Unreadable or non-UTF-8 files have no mentions.

## Writing

`relations::set_blockers` sets a ticket's blockers: references within its system go to `dependencies`, others to `blocked by` entries in `relations:`, leaving other entries in place. `task edit --dep` and `task create --dep` write through it.

## Where to look

- `crates/devkit-core/src/relations.rs`, `config.rs` (`merge_relations`), `workspace.rs` (`FileRecord`, `link`, `verify`, `links`), `workspace/parse.rs`
- `crates/devkit-core/tests/relations.rs`
