# Workspace
Specs: SYS-001, SYS-002, SYS-003, SYS-004, STORE-005, STORE-006

How core turns a repository into systems and items, and resolves references between them.

## Opening

A workspace is opened at the folder holding `devkit.toml`; `find_root` walks up from any folder to find it. The configuration is validated as a whole before anything is read: system names are identifiers, names and paths are unique, and paths stay inside the repository. An invalid configuration stops the open with the reason.

Reading then runs in three steps: `sources` lists every file to read with its modification time and size, without opening any; `parse` turns one file into a `FileRecord` (its items, problems and declared relations) that depends on no other file; `assemble` joins the records, indexes items by system and ID, and resolves relations ([relations.md](relations.md)). `Workspace::open` runs all three; the index caches `parse` per file ([index.md](index.md)).

## Discovery

Each system is read from fixed locations under its path:

| Location | Kind |
|---|---|
| `backlog/tasks`, `backlog/completed`, `backlog/archive/tasks` | ticket (active, completed, archived) |
| `backlog/drafts`, `backlog/archive/drafts` | draft |
| `backlog/milestones`, `backlog/archive/milestones` | milestone |
| `docs/specs/*.md` | requirements, one per `CODE-NNN:` heading |
| `docs/adr/NNNN-*.md` | ADR |
| `docs/design/**/*.md` | design document |
| the system's `tests` patterns (default `tests`) | test file |

Test files are listed after every system's other files. A ticket's frontmatter fields and checklist progress are kept on its item, so listing tickets needs no second read.

Nothing outside these locations is read, so an undeclared folder with its own `backlog/` is invisible, and Backlog.md's `decisions/` and `readme.md` files are not items. A file is kept only if the system reading it is its owner, the deepest declared path containing it; a root system therefore never picks up a nested system's files.

A requirement is a heading of any level whose text is `CODE-NNN: Title`, outside fenced code, where `CODE` is the spec file's frontmatter `code`. Its status is the first non-blank line after the heading, read as `approved`, `future`, another value, or missing; judging those is left to `check`.

A file that cannot be read as its location implies (no `id`, no spec `code`, a requirement under another code, an ADR name without a 4-digit number) is recorded as a problem with file and line, and discovery continues. Duplicate IDs are kept as found.

## References

A reference is `ID` or `system:ID`. Without a system it resolves in the referring item's system. Ticket, draft and milestone IDs match regardless of case, as Backlog.md matches them; requirement and ADR IDs match exactly. Design documents are linked by path, not by ID. Resolution reports found, not found, unknown system, or ambiguous with every match, so callers decide how to treat duplicates.

## Where to look

- `crates/devkit-core/src/config.rs`, `workspace.rs`, `item.rs`
- `crates/devkit-core/tests/workspace.rs`
