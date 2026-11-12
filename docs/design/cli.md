# Command line
Specs: CLI-001, CLI-002, CLI-003, CLI-004, SYS-005

How the `devkit` binary turns Backlog.md-style ticket commands into core reads and writes.

## Commands

| Command | Does |
|---|---|
| `task <id>`, `task view <id>` | show one ticket |
| `task list` | active tickets grouped by status; filters `-s`, `-l` (all must match), `-m`, `-a` |
| `task create <title>` | new ticket with the next ID |
| `task edit <id>` | change fields and sections |

`<id>` is `3`, `TASK-3` or `system:TASK-3`; a bare number takes the system's `task_prefix` from `backlog/config.yml`. Edit and create take Backlog.md's flags for the fields flow uses: `-t`, `-d`, `-s`, `-l`, `--add-label`, `--remove-label`, `-a`, `-m`, `--dep`, `--plan`, `--notes`, `--append-notes`, `--final-summary`, `--ac`, `--check-ac`, `--uncheck-ac`. List values are comma-separated or repeated, and an empty value clears. `--dep` writes blockers within the system to `dependencies` and others, given as `system:ID`, to `relations:` ([relations.md](relations.md)). Any other flag is a usage error (exit 2) whose message points to `backlog` ([ADR 0014](../adr/0014-own-output-backlog-files-and-flags.md)).

## Scope

The system a command acts on is, in order: the system in a `system:ID` reference, `--system`, the system owning the working directory. Without any of these, reads cover every system and print IDs as `system:ID`, and writes fail with the list of systems.

## Reading

Each command opens the workspace, which discovers every system's items, and reads the ticket files it shows. Output is plain text by default (`--plain` is accepted and changes nothing), or JSON with `--json` following `docs/schema/v1.json`: an envelope `{schema, kind, ...}` holding a `task` or a `tasks` list. Fields are read as written in the file; a field that fails to parse is reported as missing.

## Writing

An edit applies every flag to the parsed ticket in memory, in a fixed order: shared fields, title, labels, `updated_date`, appended notes, checklist changes. Any failure (unknown status, missing checklist item) stops before the write. The file is then written through core's `Workspace::write`: the content read is compared with the file on disk, the new text goes to a temporary file in the same folder, and a rename puts it in place. A failure at any point leaves the file as it was and exits 1 with the ticket ID and path.

Create allocates the highest ticket number in the system plus one, completed and archived tickets included, writes Backlog.md's default keys (`created_date` and `updated_date` as `YYYY-MM-DDTHH:MM:00Z`), adds the configured Definition of Done items, and names the file as Backlog.md does: `task-12 - Title-in-words.md`. It refuses to replace an existing file.

`--append-notes` inserts after the last non-blank line of the notes, so the earlier text keeps every byte.

## Where to look

- `crates/devkit-cli/src/main.rs`; `crates/devkit-core/src/backlog.rs`, `workspace.rs` (`write`, `next_ticket_id`)
- `crates/devkit-cli/tests/cli.rs`
- `docs/schema/v1.json`
