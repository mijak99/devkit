# Command line
Specs: TUI-001, CLI-011, TUI-011, CLI-001, CLI-002, CLI-003, CLI-004, CLI-005, CLI-008, CLI-010, CLI-012, CLI-013, CLI-014, CLI-015, SYS-005, TRACE-003, AGENT-001, AGENT-002, AGENT-003, AGENT-004, AGENT-005, AGENT-006, AGENT-007, AGENT-008, AGENT-009, CLI-009

How the `devkit` binary turns Backlog.md-style ticket commands into core reads and writes.

## Commands

| Command | Does |
|---|---|
| `task <id>`, `task view <id>` | show one ticket |
| `task list` | active tickets grouped by status; filters `-s`, `-l` (all must match), `-m`, `-a` |
| `task create <title>` | new ticket with the next ID |
| `task edit <id>` | change fields and sections |
| `task move <id> --before\|--after <id>` | place a ticket beside another of its board column (`tickets::move_ticket`, [web.md](web.md)) |
| `task archive <id>`, `task unarchive <id>` | move the file to or from `backlog/archive/tasks`, content unchanged |
| `trace <ref>` | an item's relations to `--depth` ([index.md](index.md)) |
| `matrix <from> <to>` | items of one kind against the items of another they reach |
| `search <words> [--kind <k>] [-s\|-l\|-m\|-a <v>] [--priority <p>] [--limit <n>]` | tickets, requirements, ADRs and design documents holding every word; `devkit_core::search` ([web.md](web.md#search)) |
| `adr list` | ADRs with title and status, read from their files |
| `milestone list`, `milestone create <title>`, `milestone close <id>` | active milestones with their progress; add one, archive a finished one (`devkit_core::settings`, [web.md](web.md)) |
| `check [--since <rev>]` | findings for flow's rules; exit 1 on errors ([check.md](check.md)) |
| `next task\|adr\|req <CODE>` | the next free ID in the current system ([ids.md](ids.md)) |
| `renumber <ref> [--rewrite <file>]` | give an item the next ID and rewrite references to it |
| `migrate [--dry-run]` | apply migrations and commit, or print their diff ([migrations.md](migrations.md)) |
| `hook install`, `hook commit-msg <file>` | install and run the commit-msg hook ([commits.md](commits.md)) |
| `release list <system>`, `release plan <system> <version>`, `release notes <system> [version]`, `release create <system> <version>`, `release show <system> <name>` | releases (git tags) and planned ones, their notes, a plan's review or the unreleased changes, creating a tag, composite releases ([releases.md](releases.md)) |
| `serve [--port <n>] [--no-open]` | the web board on 127.0.0.1, printing its address ([web.md](web.md)) |
| `tui [--serve [--port <n>] [--open]]` | the terminal board ([tui.md](tui.md)); with `--serve` also the web board, its address in the footer |
| `instructions [topic]` | the agent usage guide, or one of its `##` sections |
| `init` | write devkit's block into `AGENTS.md` and `CLAUDE.md` |
| `skills install [--project] [--force]` | write the agent skills where harnesses read them |

`<id>` is `3`, `TASK-3` or `system:TASK-3`; a bare number takes the system's `task_prefix` from `backlog/config.yml`. Edit and create take Backlog.md's flags for the fields flow uses: `-t`, `-d`, `-s`, `-l`, `--add-label`, `--remove-label`, `-a`, `-m`, `--dep`, `--plan`, `--notes`, `--append-notes`, `--final-summary`, `--ac`, `--check-ac`, `--uncheck-ac`, `--remove-ac` (CLI-011), and `--dod`, `--check-dod`, `--uncheck-dod`, `--remove-dod` (CLI-015). List values are comma-separated or repeated, and an empty value clears. `--dep` writes blockers within the system to `dependencies` and others, given as `system:ID`, to `relations:` ([relations.md](relations.md)). Any other flag is a usage error (exit 2) whose message points to `backlog` ([ADR 0014](../adr/0014-own-output-backlog-files-and-flags.md)).

## Search

`search` joins its arguments into one query and calls `devkit_core::search`, the function behind the web UI's search. Without `--kind` and filters it covers every searched kind; a filter limits it to tickets. `--status`, `--label`, `--milestone`, `--assignee` and `--priority` each take one value and match ignoring case, as in the web UI. A query with neither words nor filters finds nothing. Plain text prints `ID - title (kind)` per result, `system:ID` when more than one system is covered, the matching line indented beneath it, and `showing n of total` when `--limit` cut the list; `--json` is the `search` envelope in `docs/schema/v1.json`, with the same fields as the web API's results.

## Scope

The system a command acts on is, in order: the system in a `system:ID` reference, `--system`, the system owning the working directory. Without any of these, reads cover every system and print IDs as `system:ID`, and writes fail with the list of systems.

## Reading

Each command opens the workspace through the index ([index.md](index.md)). `task list` takes its fields from the discovered items and reads no ticket file; `task <id>` reads the one it shows. Output is plain text by default (`--plain` is accepted and changes nothing), or JSON with `--json` following `docs/schema/v1.json`: an envelope `{schema, kind, ...}` holding, by command, a `task`, `tasks`, `results`, `adrs`, `milestones`, a `trace`, a `matrix`, findings or a release. `trace` and `matrix` also print markdown tables with `--markdown`. Fields are read as written in the file; a field that fails to parse is reported as missing.

## Writing

An edit applies every flag to the parsed ticket in memory, in a fixed order: shared fields, title, labels, `updated_date`, appended notes, checklist changes. Any failure (unknown status, missing checklist item) stops before the write. The file is then written through core's `Workspace::write`: the content read is compared with the file on disk, the new text goes to a temporary file in the same folder, and a rename puts it in place. A failure at any point leaves the file as it was and exits 1 with the ticket ID and path.

Create allocates the next ticket number ([ids.md](ids.md)), writes Backlog.md's default keys (`created_date` and `updated_date` as `YYYY-MM-DDTHH:MM:00Z`), adds the configured Definition of Done items, and names the file as Backlog.md does: `task-12 - Title-in-words.md`. It refuses to replace an existing file.

`--append-notes` inserts after the last non-blank line of the notes, so the earlier text keeps every byte.

After a successful `create`, `edit`, `move`, `archive` or `unarchive`, the CLI writes through `tickets::save`, which the web server and the terminal board also use (WEB-018, TUI-010), and which commits. It reads the system's `auto_commit` and `bypass_git_hooks` from `backlog/config.yml` (`BacklogConfig`). When `auto_commit` is true it calls `devkit_core::git::commit_paths` with the paths the command wrote (both paths for an archive move): `git add -A -- <paths>` then `git commit -- <paths>`, with `--no-verify` when `bypass_git_hooks` is true. Naming the paths keeps other staged or modified files out of the commit. The message is `chore(backlog): <create|update|archive|unarchive> <ID>` with a `Task: <ID>` trailer, so the commit-msg hook and `check --since` see the ticket. The write has already happened, so a git failure prints a warning and the command still exits 0; outside a repository nothing is committed. Every UI's writes commit the same way; none applies the setting itself ([ADR 0023](../adr/0023-behaviour-belongs-to-the-engine.md)).

## Agent guidance

`skills/` holds one folder per agent skill: `devkit`, the usage guide, and the `flow-*` workflow skills. The binary embeds them, so what it installs and prints always matches it ([ADR 0030](../adr/0030-workflow-skills-ship-with-devkit.md)). `instructions` prints the body of the `devkit` skill (frontmatter dropped) and `instructions <topic>` the `## ` section of that name, ignoring case.

`skills install` copies every skill to `.claude/skills/` (Claude Code) and `.agents/skills/` (Codex, Cursor, GitHub Copilot, Gemini CLI, OpenCode), under the home folder or, with `--project`, the repository root. Beside the files it keeps a record with a hash of each file as devkit wrote it. A file that matches neither its record nor the running version was edited, and a folder without a record belongs to someone else, unless its content is already right: both are skipped, as is a skill folder that is a link, since writing through it would change files elsewhere. The rest is still installed, also when one skill cannot be written, and the command fails. While files change, the record holds the old and the new hashes, so an interrupted install is recognised and finished by the next run. Hashes ignore carriage returns, because git may convert a committed skill's line endings. Nothing is deleted.

`init` and `instructions` run without a `devkit.toml`, and so does `skills install` without `--project`. `init` works in the repository root (the folder of `devkit.toml`, else the working directory). It writes a default `devkit.toml` there when none exists (the binary's schema, `profile = "flow@1"`, one system named after the folder with every character other than letters, digits, `-` and `_` replaced by `-`, `path = "."`, `tag = "v{version}"`) and leaves an existing one alone. With a new `devkit.toml` it also writes a `backlog/config.yml` when there is none, holding only the statuses the flow skills use, since Backlog.md's default ones have no Review. When a `.gitignore` exists it gets a `.devkit/` line unless a line (`.devkit` or `.devkit/`, with or without a leading `/`) already covers it; none is created. In `AGENTS.md` and `CLAUDE.md`, writes the current block over the text from `<!-- devkit:begin -->` to `<!-- devkit:end -->`, or appends the block when there is none, creating a missing file. Text outside the markers is not touched, so running it again changes nothing.

## Where to look

- `crates/devkit-cli/src/main.rs`, `task.rs`, `maintain.rs`, `serve.rs`, `common.rs`, `graph.rs`, `agents.rs`, `skills.rs`; `skills/`; `crates/devkit-core/src/backlog.rs`, `workspace.rs` (`next_ticket_id`), `workspace/write.rs` (`write`)
- `crates/devkit-cli/tests/cli.rs`
- `docs/schema/v1.json`
