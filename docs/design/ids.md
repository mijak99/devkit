# IDs
Specs: IDS-001, IDS-002, IDS-003, IDS-004, IDS-005

How `next` allocates IDs and `renumber` moves an item to a new one.

## Allocation

`renumber::next_id(workspace, system, kind, code)` reads the discovered items and, for tickets and ADRs in a Git repository, the names of the files ever added to the system's item folders on a local or remote-tracking branch ([ADR 0032](../adr/0032-ticket-and-adr-numbers-allocated-above-every-branch.md)). One `git log` lists them, with lazy fetching off, so nothing is read from the network. An error from Git stops the allocation; without a repository the items alone decide.

| Kind | Next ID |
|---|---|
| ticket | highest `PREFIX-n` among the system's tickets (active, completed, archived), here and on the branches, plus one; the prefix is `task_prefix` from `backlog/config.yml` |
| ADR | highest 4-digit number, here and on the branches, plus one, `0015` |
| requirement | highest number under the given capability code plus one, zero-padded to at least 3 digits, `AUTH-008` |

`task create` allocates through the same function.

## Renumbering

`renumber::plan(workspace, item, rewrite)` works out every change before anything is written:

- **References.** Every relation touching the item gives a file and line, and for an ADR so does every `Status: Superseded by` naming it. In ticket files the `dependencies`, `parent_task_id` and `relations:` values are rewritten through the frontmatter, entry by entry. In spec, ADR and design files the listed lines are rewritten. In a design document every link to a renumbered ADR's file gets the new number and file name. In test files every mention is. A mention counts as a reference only when it is a whole token naming the item: `system:ID` with the item's system, or `ID` in a file of the item's system. Prose elsewhere is left as written.
- **Shared IDs.** When another item of the same kind and system has the same ID, references cannot be told apart. They are left unchanged and returned as file and line, except in files given with `--rewrite`. Links to an ADR name its file, so they are always rewritten. The item is then named by its file path.
- **The item.** A ticket gets the new `id` and a line `Renumbered: OLD -> NEW (YYYY-MM-DD)` appended to its notes, which keeps old commit trailers resolvable. A requirement's heading and an ADR's `# NNNN.` heading change. Ticket and ADR files whose name starts with the old ID are renamed.

`renumber::offer` gives a UI what it asks before writing: the plan with the files chosen so far, and every file that can be chosen. A UI writes only the plan it showed (WEB-022).

`renumber::apply` writes the plan and commits it as ticket changes are committed (IDS-005, [ADR 0033](../adr/0033-every-operation-in-core-and-offered-by-every-ui.md)). Existing commits are never touched.

## Writing everything or nothing

`Workspace::write_all(changes)` applies a batch of changes, each a path, the content read when planning (or none, for a new file), and the new content (or none, to delete):

1. Every file is compared with what was read; a difference stops the batch before anything is written.
2. New contents are written beside their targets as `.name.devkit-tmp`.
3. Each target is moved aside to `.name.devkit-bak` and its new content moved in. On any failure the steps done so far are undone in reverse and the temporary files removed.
4. The `.devkit-bak` files are deleted.

The item's own file comes last in the batch, after the references.

## Where to look

- `crates/devkit-core/src/renumber.rs`; `workspace/write.rs` (`write_all`, `Change`)
- `crates/devkit-core/tests/ids.rs`; `crates/devkit-cli/tests/cli.rs` (`next_and_renumber`)
