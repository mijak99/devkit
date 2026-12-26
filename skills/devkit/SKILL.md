---
name: devkit
description: How to call the devkit CLI in a repository with a devkit.toml - ticket commands, output formats, references between items, commit trailers and check. Use before running devkit, writing a commit message in such a repository, or reading devkit's output. Workflow rules (triage, spec, design, ADR, deliver) come from the flow-* skills, not from here.
---

# devkit

devkit keeps tickets (Backlog.md files), specs, ADRs and design documents in the repository and checks the references between them. A repository using it has a `devkit.toml` at its root. Run `devkit` anywhere inside it; this guide matches the binary that prints it (`devkit instructions`).

## Commands

| Command | Does |
|---|---|
| `devkit task <id>` | show one ticket |
| `devkit task list [-s <status>] [-l <label>] [-m <milestone>] [-a <who>]` | active tickets grouped by status |
| `devkit task create <title> [flags]` | new ticket with the next ID |
| `devkit task edit <id> [flags]` | change a ticket; nothing is written if any flag fails |
| `devkit task move <id> --before <id>`, `--after <id>` | place a ticket beside another in its board column; `task edit -s` changes the column |
| `devkit task archive <id>`, `task unarchive <id>` | move a ticket to or from the archive |
| `devkit search <words> [--kind <k>] [-s <status>] [-l <label>] [--limit <n>]` | tickets, requirements, ADRs and design documents holding every word |
| `devkit adr list` | ADRs with their status |
| `devkit milestone list`, `milestone create <title>`, `milestone close <id>` | active milestones with their progress; add one; archive a finished one |
| `devkit trace <ref> [--depth n]` | an item's incoming and outgoing relations |
| `devkit matrix <from-kind> <to-kind>` | items of one kind against the items of another they reach |
| `devkit check [--since <rev>]` | flow's rules and broken references; exit 1 on errors |
| `devkit next task`, `next adr`, `next req <CODE>` | the next free ID |
| `devkit renumber <ref>` | give an item the next ID and rewrite references to it; when two branches took the same number, run it on one of them before merging |
| `devkit release list <system>`, `release plan <system> <version>`, `release notes <system> [version]`, `release create <system> <version>` | releases are git tags: list them (planned ones first), plan one (`--title`, `--notes`, `--rename`; tickets join with `task edit --release <version>`), show a release's notes, a plan's review or (without a version) the unreleased changes, or tag HEAD (unfinished planned tickets lose their release, shipped tickets in no release get this one) |
| `devkit migrate [--dry-run]` | bring files up to this devkit's schema, and commit |
| `devkit hook install` | install the commit-msg hook that checks trailers |
| `devkit serve` | the web board on 127.0.0.1 |
| `devkit tui` | the terminal board: view, search, edit and move tickets |
| `devkit init` | add the devkit pointer to `AGENTS.md` and `CLAUDE.md` |
| `devkit skills install [--project] [--force]` | write this guide and the flow skills to `.claude/skills` and `.agents/skills`, in the home folder or the repository; run it again after upgrading devkit |
| `devkit instructions [topic]` | this guide, or one section of it |

`create` and `edit` take Backlog.md's flags: `-t` title, `-d` description, `-s` status, `-l` labels (replace), `--add-label`, `--remove-label`, `-a` assignees, `-m` milestone, `--dep` blockers, `--plan`, `--notes` (replace), `--append-notes` (keep what is there), `--final-summary`, `--ac` (add a criterion), `--check-ac n`, `--uncheck-ac n`, `--remove-ac n` (delete a criterion; the later ones are renumbered), and the same for the Definition of Done: `--dod`, `--check-dod n`, `--uncheck-dod n`, `--remove-dod n`. Lists are comma-separated or repeated; an empty value clears. Any other flag is an error, so do not guess flags.

In a repository with several systems, a command acts on `--system <name>`, else the system containing the working directory. Reads with neither cover every system; writes fail and list the systems.

## Output

Plain text by default (`--plain` is accepted). `--json` prints an envelope `{"schema": 1, "kind": ..., ...}` holding a `task`, `tasks`, `search`, `adrs`, `milestones`, `trace` or `matrix`; prefer it when parsing. `trace` and `matrix` also take `--markdown`. Errors go to stderr with exit code 1; usage errors exit 2.

## References

An item is named by its ID: a ticket `TASK-12` (or just `12` in ticket commands), a requirement `AUTH-003`, an ADR `0007`. A design document or test file is named by its path. An ID resolves in the referring item's system; write `system:ID` for another system's item.

Relations are written in the files:

- ticket frontmatter: `dependencies` (blocked by), and `relations:` entries `<type> <ref>`, such as `relates TASK-4`;
- `Key: value` lines directly under a spec requirement heading or a document's `# Title`: the key names the type (`Specs: AUTH-001, AUTH-002` means covers), values are comma-separated;
- links in a design document to an ADR's file (`[ADR 0007](../adr/0007-storage.md)`): the document cites that ADR, so link an ADR where it explains something and keep no list of ADRs; `devkit matrix adr design` shows the ADRs that reach no document;
- test files: any `CODE-123` they mention verifies that requirement. Only files matched by the system's `tests` in `devkit.toml` are read, and the ID must stand alone as a word (`CODE-123_name` does not count); see `devkit instructions check`.

## Commits

Put references in trailers at the end of the message:

```
feat(auth): lock accounts after failed logins

Task: TASK-12
Req: AUTH-003, AUTH-004
ADR: 0009
```

`Task:` names the ticket, `Req:` the requirements covered, `ADR:` an ADR written or superseded. A `[TASK-12]` in the subject also counts. In a commit touching several systems, qualify IDs as `system:ID`. The commit-msg hook (`devkit hook install`) rejects references that name nothing; a `Migration:` trailer marks a migration commit.

## Check

`devkit check` prints `path:line: severity RULE: message` per finding and a count; exit 1 means errors. Fix errors before handing over; warnings are advisory. Rules cover dangling references, duplicate IDs, edited accepted ADRs, supersession, change wording in specs and design documents, requirements no test names, tickets in Review or Done without a final summary or with unchecked acceptance criteria, requirement statuses, and files in an outdated shape (run `devkit migrate`). `--since <rev>` also checks that each commit after `rev` names a ticket.

"CHECK-007: X has no test naming it" for a requirement that does have tests means the tests are not found, not that they are missing. In `devkit.toml`, a system's `tests` is a list of paths relative to the system's `path`, default `["tests"]`: a name is that exact folder (not a `tests` folder deeper down), `*` matches within one path segment, `**` across segments, and a folder includes every file below it. Tests beside the source need a pattern such as `src/**/*.test.ts`. Also check that the ID is written as a separate word and that the test file belongs to the requirement's system (otherwise write `system:ID`). Do not edit tests or specs to silence it; fix `tests`. The full key list is in the README's Configuration section.
