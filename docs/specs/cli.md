---
capability: Command line
code: CLI
---
# Command line

Purpose: the ticket commands the flow skills and people use, with output for both.

## Requirements

### CLI-001: Ticket commands
Status: approved
devkit SHALL provide `task create`, `task <id>` (view), `task list` and `task edit`, accepting Backlog.md's flags for the operations the flow skills use: status (`-s`), labels (`-l`), plan (`--plan`), notes (`--append-notes`, `--notes`), final summary (`--final-summary`), acceptance criteria (`--ac`, `--check-ac`, `--uncheck-ac`, `--remove-ac`), assignee (`-a`), milestone, release (REL-016), priority (`--priority high|medium|low`, any case, written lowercase as Backlog.md does) and dependencies. An unknown priority SHALL be an error with nothing written; an empty one clears it.

### CLI-002: Append never overwrites
Status: approved
`--append-notes` SHALL add to existing implementation notes and SHALL NOT remove or alter earlier notes.

### CLI-003: Machine output
Status: approved
Every read command SHALL support `--plain` (stable text) and `--json` (a documented, versioned schema, `docs/schema/v<N>.json`).

### CLI-004: Errors
Status: approved
A failed command SHALL exit non-zero and state what failed and which file or ID was involved. It SHALL leave every file unchanged.

### CLI-005: Speed
Status: approved
`task list` over 5,000 tickets SHALL complete in under 50 ms when the index is current.

### CLI-007: Archive
Status: approved
`task archive <id>` SHALL move a ticket's file to its system's `backlog/archive/tasks` and `task unarchive <id>` SHALL move it back to `backlog/tasks`, leaving the content unchanged. Tickets are archived, not deleted.

### CLI-008: Status change and board position
Status: approved
Changing a ticket's status with `task edit -s` SHALL remove its ordinal, as moving it to another column on the board does (WEB-002). Setting the status it already has SHALL leave the ordinal.

### CLI-009: Search
Status: approved
`search <words>` SHALL list the tickets, requirements, ADRs and design documents whose ID, title or text holds every word, ignoring case, with the first line holding a word. A word of letters and digits, such as `WEB006`, SHALL also match the ID written with its dash, `WEB-006`. The item whose ID is the whole query SHALL come first, then the items whose ID and title hold every word. `--kind` SHALL narrow it to one kind; a status, label, milestone, assignee or priority filter SHALL narrow it to the tickets matching all filters given. It SHALL cover the system given by `--system` or containing the working directory, else every system, and `--limit` SHALL cut the list while `--json` still reports the total. The web UI's search (WEB-006) SHALL return the same results.

#### Scenario: Words in any order
- GIVEN a requirement whose text holds `lock` and `accounts`
- WHEN `search accounts lock` runs
- THEN the requirement is listed with the line holding the first word found

#### Scenario: Filter only
- GIVEN tickets in several statuses
- WHEN `search -s "In Progress"` runs
- THEN only the tickets in progress are listed

### CLI-012: ADR list
Status: approved
`adr list` SHALL list the ADRs in number order, each with its title and its `Status:` as written. It SHALL cover the system given by `--system` or containing the working directory, else every system, one after the other.

### CLI-013: Milestones
Status: approved
`milestone list` SHALL list the active milestones in ID order, each with its title and how many of the active and completed tickets that name it, by ID or title, have the system's last configured status; it covers systems as `adr list` does (CLI-012). `milestone create <title>` SHALL add an active milestone with the next ID, and `milestone close <id>` SHALL archive one, with the same files, refusals (WEB-009, WEB-011) and commits (WEB-018) as the web UI. Both act on one system, which `close` also takes from an ID written `system:ID`; without one they SHALL fail and list the systems.

#### Scenario: Closing with an unfinished ticket
- GIVEN milestone `m-1` named by a ticket that is not in the last status
- WHEN `milestone close m-1` runs
- THEN it exits 1 naming the ticket, and no file is written

### CLI-014: Order within a column
Status: approved
`task move <id> --before <id>` and `task move <id> --after <id>` SHALL place a ticket directly above or below another ticket of its board column, writing the same files as the same move on the web board (WEB-002) and committing them as CLI-010 commits an edit. A ticket that is already there SHALL be left alone, with nothing written and exit code 0. The other ticket SHALL be of the same system and status, and like the first active, completed or archived; otherwise the command SHALL exit 1 with nothing written.

#### Scenario: First in a column without ordinals
- GIVEN `TASK-1` and `TASK-2` in `To Do`, in that order and without ordinals
- WHEN `task move 2 --before 1` runs
- THEN `TASK-2` is first and only its file is written

#### Scenario: Another column
- GIVEN `TASK-1` in `To Do` and `TASK-2` in `Done`
- WHEN `task move 1 --after 2` runs
- THEN it exits 1 saying that `2` is not in the column of `TASK-1`

### CLI-011: Remove an acceptance criterion
Status: approved
`task edit --remove-ac <n>` SHALL delete acceptance criterion `n` and renumber the criteria after it, so they run from 1 without a gap. Several numbers, comma-separated or repeated, SHALL all refer to the numbering before the edit. A number with no criterion SHALL be an error with nothing written (CLI-004). Removing the last criterion SHALL remove the section, unless it holds other text. A blank `--ac` adds nothing. The web UI SHALL offer the same removal.

#### Scenario: Remove the first of three
- GIVEN a ticket with criteria #1 A, #2 B, #3 C
- WHEN `task edit 1 --remove-ac 1` runs
- THEN the ticket holds #1 B and #2 C

#### Scenario: Several at once
- GIVEN criteria #1 A, #2 B, #3 C
- WHEN `task edit 1 --remove-ac 1,3` runs
- THEN the ticket holds only #1 B

### CLI-015: Definition of Done items
Status: approved
`task create` and `task edit` SHALL take `--dod <item>`, repeatable, adding an item to the ticket's Definition of Done, on create after the items the configuration adds. `task edit` SHALL take `--check-dod`, `--uncheck-dod` and `--remove-dod` with item numbers, comma-separated or repeated, which behave as `--check-ac`, `--uncheck-ac` and `--remove-ac` do for acceptance criteria (CLI-011). Each flag SHALL write the same content as Backlog.md's flag of the same name; a blank item adds nothing.

#### Scenario: A number that names no item
- GIVEN a ticket with one Definition of Done item
- WHEN `task edit 1 --check-dod 1,9` runs
- THEN it exits 1 naming item 9, and item 1 is not checked

### CLI-006: MCP adapter
Status: future
The CLI's operations SHALL be available as an MCP server for agents without a shell.

### CLI-010: Auto-commit
Status: approved
When a system's `backlog/config.yml` sets `auto_commit: true` and the system is in a git repository, `task create`, `task edit`, `task move`, `task archive` and `task unarchive` SHALL commit the files they wrote, and only those files, with a subject `chore(backlog): <verb> <ID>` (`update` for an edit or a move) and a `Task: <ID>` trailer. `bypass_git_hooks: true` SHALL make that commit skip git hooks. Both default to false. When the commit fails the files stay written and the command SHALL print a warning and exit 0. Outside a git repository nothing is committed. The terminal board commits its writes the same way (TUI-010).

#### Scenario: Only the ticket is committed
- GIVEN `auto_commit: true` and another file staged
- WHEN `task edit 1 -s Done` runs
- THEN one commit holds the ticket file alone and the other file is still staged
