# Relations
Specs: LINK-001, LINK-002, LINK-003, LINK-004, LINK-005, LINK-006

How core collects typed relations between items while opening a workspace, and how they are read from either end.

## Types

`Config::relations` holds the default table with each `[[relation]]` from `devkit.toml` applied: a configured type is added, or replaces the default of the same name.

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

Opening a workspace runs three passes: discovery of each system's files, test scanning, then linking.

During discovery each declaration is recorded as (declaring item, name as written, reference, line):

| Source | Declares |
|---|---|
| ticket `dependencies` | `blocked by` each entry |
| ticket `parent_task_id` | `child` the parent |
| ticket `relations:` entries `<type> <ref>` | that type; the reference is the last word, so names may contain spaces |
| `Key: value` lines directly under a requirement heading or a document's `# Title` | the type the key names (`Specs` names `covers`), one per comma-separated reference |

Header keys that name no type, such as `Status:` and `Date:`, are skipped. A `relations:` entry naming no type is a problem with file and line.

Linking resolves each reference from the declaring item's system, as `Workspace::resolve` does, and orients the relation: a declaration by reverse name makes the declaring item the target. A reference that resolves to nothing but is a capability code (`STORE`, `worker:API`) stands for every requirement of that capability; anything else becomes `End::Missing`. An ambiguous reference links to every match, so `check` can report the duplicate.

## Tests

Each system's `tests` patterns are expanded relative to its path: `*` within a segment, `**` across segments, a matched folder giving every file below it. Matched files owned by the system become `Kind::Test` items whose ID is their path. Each file's tokens that look like `CODE-123` or `system:CODE-123` and resolve to a requirement give one `verifies` relation per requirement, at the line of its first mention. Unreadable or non-UTF-8 files are skipped. Test scanning runs after every system's discovery, so a test can name another system's requirement.

## Writing

`relations::set_blockers` sets a ticket's blockers: references within its system go to `dependencies`, others to `blocked by` entries in `relations:`, leaving other entries in place. `task edit --dep` and `task create --dep` write through it.

## Where to look

- `crates/devkit-core/src/relations.rs`, `config.rs` (`merge_relations`), `workspace.rs` (`declare_*`, `discover_tests`, `link`, `links`)
- `crates/devkit-core/tests/relations.rs`
