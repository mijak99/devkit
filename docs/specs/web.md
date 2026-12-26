---
capability: Web UI
code: WEB
---
# Web UI

Purpose: a local browser interface for planning and browsing, with the same semantics as the CLI.

## Requirements

### WEB-001: Local server
Status: approved
`serve` SHALL start the web UI from the same binary on a local port, with no other runtime required.

### WEB-002: Board
Status: approved
The board SHALL show tickets in one column per configured status. Moving a ticket to another column SHALL change only its status and remove its ordinal, so it takes its place there by priority and ID. Moving it within a column SHALL change its order, writing the moved ticket and only those other tickets whose ordinal must change for the new order to hold. A ticket whose status the configuration does not list SHALL be reorderable within its column.

#### Scenario: First reorder in a column without ordinals
- GIVEN a column whose tickets have no ordinal
- WHEN a ticket is moved to the top of it
- THEN only that ticket's file is written

#### Scenario: Drop that keeps the order
- GIVEN a ticket in a column
- WHEN it is dropped where it already is
- THEN no file is written

### WEB-003: Create and edit tickets
Status: approved
A user SHALL be able to create a ticket, edit every field the CLI can edit, including acceptance criteria, labels, milestone and relations, and archive and unarchive it (CLI-007).

### WEB-004: Same writes as the CLI
Status: approved
An edit made in the web UI SHALL produce the same file content as the equivalent CLI command.

### WEB-005: Changes on disk
Status: approved
Changes to files made outside the web UI SHALL appear in open views without a reload. Saving an item whose file changed after it was opened SHALL be refused, with the current version shown.

### WEB-006: Search and filter
Status: approved
A user SHALL be able to search the text of tickets, requirements, ADRs and design documents, and filter tickets by status, label, milestone, assignee, priority and release.

#### Scenario: Release filter
- GIVEN tickets in releases `0.9.0` and `0.10.0` and one in no release
- WHEN a user filters on release
- THEN `0.10.0` is offered before `0.9.0`, and choosing it shows only the tickets in that release

### WEB-007: System filter
Status: approved
Every view SHALL be filterable to one system, several systems or all systems, and SHALL show each item's system.

### WEB-008: Item pages
Status: approved
Each item SHALL have a page showing its content and its relations in both directions, each relation leading to the related item's page.

### WEB-009: Configuration
Status: approved
A user SHALL be able to view and edit statuses, labels, milestones, systems, relation types and tag patterns. A change that would leave the configuration invalid SHALL be refused with the reason. A change is invalid when the edited file would not load, or when it would change what existing files mean: a status or label that an active or completed ticket uses is removed, a milestone is renamed or archived while an active or completed ticket names it (archiving one is allowed when every such ticket has the system's last configured status), a relation type or name that a relation uses is removed, or an existing item would belong to another system. A change of milestones SHALL also be refused, naming both files, while two active ones share an ID.

#### Scenario: Removing a status in use
- GIVEN a ticket with status `Review`
- WHEN `Review` is removed from the statuses
- THEN the change is refused, naming the ticket, and no file is written

#### Scenario: Archiving a milestone
- GIVEN milestone `m-1` named by one ticket with the last configured status and by one with another status
- WHEN `m-1` is archived
- THEN the change is refused, naming the unfinished ticket; once that ticket also has the last status the change is accepted and the file moves to `backlog/archive/milestones`

#### Scenario: Duplicate system path
- GIVEN a system with path `worker`
- WHEN another system is given the path `./worker`
- THEN the change is refused, naming both systems

### WEB-010: Rendered content
Status: approved
An item page SHALL show a Markdown item's text rendered (headings, lists, checklists, tables, code and links), with a way to show the text as written. Rendering SHALL NOT run or embed HTML or scripts from the file: HTML in the text is shown as text, HTML comments are hidden, and a link whose scheme is not `http`, `https` or `mailto` keeps only its text. Another item's ID in the text, and a relative link to an item's file, SHALL lead to that item's page.

#### Scenario: Script in a ticket
- GIVEN a ticket whose description holds `<script>alert(1)</script>` and `[x](javascript:alert(1))`
- WHEN its page is shown
- THEN the script tag appears as text and `x` is not a link

#### Scenario: References in a design document
- GIVEN a design document mentioning `TASK-3` and linking `[ux](web-ux.md)`
- WHEN its page is shown
- THEN `TASK-3` links to that ticket's page and `ux` to the `web-ux` design document's page

### WEB-011: Milestone planning
Status: approved
A planning view SHALL show, for each selected system, one column per active milestone and one for tickets without a milestone, each with its tickets and its progress: how many of its active and completed tickets have the system's last configured status. A ticket whose milestone names no active milestone SHALL get a column of its own, so nothing disappears. Moving a ticket to another column SHALL change only its milestone, writing the same file content as `task edit --milestone`. The view SHALL offer **New milestone**, which adds an active milestone as Settings does, and **Promote to release** on an active milestone, which plans a release from it as REL-020 says. The view SHALL also group by planned release instead of milestone: one column for tickets in no release and one per release that is planned and not made, each with its progress; a ticket whose `release` names a made release gets no column; moving a ticket sets only its `release`, as `task edit --release` does, and a refused move (REL-016) puts the card back with the reason; **New release** plans a release (REL-015); it and **Promote to release** are filled with the version REL-021 gives, and an empty version field shows an example marked as one. A milestone with at least one active or completed ticket, all with the last configured status, SHALL be marked *All done* and offer **Close**, which archives it (WEB-009) and leaves its tickets' `milestone` value as it is; nothing closes a milestone by itself. A closed milestone SHALL get no column, nor a column for the value tickets still carry for it, unless archived items are shown. Closing is refused with the reason while an unfinished ticket names the milestone.

#### Scenario: Assigning a ticket
- GIVEN a ticket without a milestone and an active milestone `m-2`
- WHEN the ticket is moved to the `m-2` column
- THEN its file gets `milestone: m-2` and no other change, and `m-2`'s progress counts it

#### Scenario: Planning a ticket into a release
- GIVEN a planned release `0.2.0` and a ticket in no release
- WHEN the ticket is moved to the `0.2.0` column in the by-release view
- THEN its file gets `release: 0.2.0` and no other change, and `0.2.0`'s progress counts it

#### Scenario: Closing a finished milestone
- GIVEN milestone `m-1` whose tickets all have the last configured status
- WHEN `m-1` is closed
- THEN its file is in `backlog/archive/milestones`, its tickets are unchanged, and the planning view has no `m-1` column

#### Scenario: Milestone named by title
- GIVEN milestone `m-1` titled `MVP` and a ticket with `milestone: MVP`
- WHEN the planning view is shown
- THEN the ticket is in the `m-1` column

### WEB-012: Release view
Status: approved
A user SHALL be able to view the unreleased changes of a system and each of its releases: the shipped tickets with their requirements grouped as in the release notes (REL-004), the partly included tickets (REL-008), the commits without a ticket, and, for the unreleased changes, the suggested version (REL-013), with the same content as `release notes`. The system's releases SHALL be offered for choosing one. For the unreleased changes a user SHALL be able to create the release: choose the version (the suggested one is offered) and edit the notes (the generated ones are offered), which creates the tag as `release create` does (REL-011) and is refused for the same reasons (REL-012), with nothing written besides the tag and the tickets REL-019 names, and nothing pushed. The page SHALL say that the tag is not pushed and how to push it. The releases offered SHALL include the planned ones, marked. Opened without a version, the page SHALL show the planned release with the lowest version, or the unreleased changes when none is planned. A planned release's page SHALL show its plan (version, goal and draft notes, each editable, with the version editable until the tag exists), its review as `release notes` gives it (REL-017) and the action to release it (REL-019). After a release is made the page SHALL name the tickets that lost their release and those that got it.

#### Scenario: Creating a release
- GIVEN unreleased changes and the latest release `0.1.0`
- WHEN the user creates `0.2.0` with notes they edited
- THEN the tag `v0.2.0` exists with those notes as its message, and the release page shows them as saved notes

### WEB-013: Diagrams
Status: approved
An item page SHALL draw a `mermaid` code block in rendered content as a diagram in the light or dark theme the page follows; the source view SHALL still show its text. The diagram SHALL be drawn by a renderer served from the binary, fetching nothing from outside the server, and SHALL NOT run script or load anything named in the diagram. A block that does not parse SHALL show its text and the parser's error.

#### Scenario: Diagram in a design document
- GIVEN a design document holding a ```` ```mermaid ```` block with `flowchart LR` and `a --> b`
- WHEN its page is shown
- THEN a diagram of `a` and `b` appears where the block was, and **Source** shows the block's text

#### Scenario: Diagram that does not parse
- GIVEN a ```` ```mermaid ```` block holding `flowchart LR` and `a -->`
- WHEN its page is shown
- THEN the block's text is shown with the error beneath it

### WEB-014: Relationship graph
Status: approved
An item page with relations SHALL show them as a diagram generated from the same relations the Relations list shows: the item and each directly related item once, and one arrow per relation in its direction, labelled with the relation type's name, so it reads from the arrow's source to its target. The graph SHALL read left to right in the order work happens: a relation whose source is the later artifact (`implements`, `verifies`, `covers`, `supersedes`) SHALL be drawn from the earlier artifact to the later, labelled with the reverse name (`implemented by`, `verified by`, `covered by`, `superseded by`); any other relation SHALL be drawn from its source to its target. The diagram SHALL follow the page's light or dark theme. Each related item's node SHALL lead to its page; the item's own node and a reference that names no item SHALL NOT link. At most 25 related items SHALL be drawn, the others counted beneath the diagram. An item without relations SHALL show no diagram. A ticket's node SHALL show the ticket's status, and a ticket with its system's last configured status SHALL be marked as done. Titles, statuses and references from files SHALL appear in it only as text: they SHALL NOT change the diagram's nodes or edges, and SHALL NOT run script.

#### Scenario: Ticket with a blocker
- GIVEN `TASK-2` with `dependencies: [TASK-1]`
- WHEN `TASK-2`'s page is shown
- THEN its graph has a `blocks` arrow from `TASK-1`, to the left of `TASK-2`, and `TASK-1`'s node leads to `TASK-1`'s page

#### Scenario: Requirement with a commit and a test
- GIVEN requirement `AUTH-001`, a commit that implements it and a test that verifies it
- WHEN `AUTH-001`'s page is shown
- THEN its graph has an `implemented by` arrow to the commit and a `verified by` arrow to the test, both to the right of `AUTH-001`

#### Scenario: Superseded ADR
- GIVEN ADR `0002` supersedes ADR `0001`
- WHEN `0001`'s page is shown
- THEN its graph has a `superseded by` arrow from `0001` to `0002`

#### Scenario: Blocker already done
- GIVEN statuses `To Do`, `In Progress`, `Done`, and `TASK-2` blocked by `TASK-1` with status `Done`
- WHEN `TASK-2`'s page is shown
- THEN `TASK-1`'s node shows `Done` and is marked as done

#### Scenario: Title that looks like diagram syntax
- GIVEN a related ticket titled `x"] --> evil["<img src=x onerror=alert(1)>`
- WHEN the page is shown
- THEN the graph has the same two nodes and one edge, and the title is shown as written

#### Scenario: Many relations
- GIVEN an item related to 30 items
- WHEN its page is shown
- THEN 25 are drawn and "5 more in Relations" is shown beneath the graph

### WEB-015: Command palette
Status: approved
A keyboard shortcut SHALL open a palette that searches tickets, requirements, ADRs and design documents of the selected systems as the search view does (WEB-006), narrowed by an optional kind, and opens the chosen item's page. With no text it SHALL list the items opened most recently in that browser.

#### Scenario: Open a requirement
- GIVEN the palette is open
- WHEN `kind:requirement lock` is typed and the first result is chosen
- THEN the page of the first requirement matching `lock` is shown

#### Scenario: Nothing typed
- GIVEN three items were opened before
- WHEN the palette opens with no text
- THEN those items are listed, newest first

### WEB-016: Folded Done column
Status: approved
The board SHALL show a board's last status column folded by default: its heading with the number of tickets in it and a toggle to unfold it and, in place of the cards, a visible button stating how many tickets are hidden that also unfolds it. Unfolding shows its cards and the toggle folds it again. The choice SHALL be kept per browser. A ticket dropped on a folded column SHALL change its status as for any column (WEB-002).

#### Scenario: First visit
- GIVEN a board whose Done column holds 12 tickets and no choice has been made
- WHEN the board is shown
- THEN the Done column shows "12", an unfold toggle and a "12 hidden tickets" button, and no cards

#### Scenario: Unfolded
- GIVEN the Done column is folded
- WHEN its toggle is used and the board is shown again later
- THEN its cards are shown and its toggle folds it

### WEB-017: Immediate feedback on the board
Status: approved
A card dropped on the board SHALL appear in its new column and place at once, before the server has answered. If the move is refused or fails, the card SHALL return to the column and place it came from and the reason SHALL be shown. While a request of the page is outstanding for longer than about 300 ms, the page SHALL show a busy indicator, and SHALL remove it when the request ends, whether it succeeded or failed. Waiting for changes on disk (WEB-005) SHALL NOT count as a request.

#### Scenario: Slow server
- GIVEN a board and a server that answers a move after two seconds
- WHEN a card is dropped on another column
- THEN the card is in that column straight away and the busy indicator shows until the answer arrives

#### Scenario: Refused move
- GIVEN a card dropped on another column that the server then refuses
- WHEN the answer arrives
- THEN the card is back in its original column and place, and the reason is shown

#### Scenario: Quick request
- GIVEN a request that completes within 300 ms
- WHEN it is made
- THEN no busy indicator is shown

### WEB-018: Same commits as the CLI
Status: approved
A ticket the web UI creates, edits, moves, archives or unarchives SHALL be committed exactly as CLI-010 commits the CLI's writes: only the files written, with the subject `chore(backlog): update|create|archive|unarchive <ID>` and a `Task: <ID>` trailer, skipping git's hooks when `bypass_git_hooks` is true, and nothing when `auto_commit` is off. Adding or closing a milestone and every settings save (WEB-009, WEB-011) SHALL be committed the same way, without a `Task:` trailer and with a subject naming the change; for `devkit.toml`, which belongs to no system, the first declared system's settings decide. The response SHALL name the commit made or, when git refused it, say why there is none, and the page SHALL show that as a message; the files stay written.

#### Scenario: A move is committed
- GIVEN `auto_commit: true`, a git repository and an unrelated file staged
- WHEN a card is moved to another column
- THEN one commit holds the ticket's file alone, with `Task: <ID>`, and the unrelated file is still staged

#### Scenario: Closing a milestone is committed
- GIVEN `auto_commit: true` and a finished milestone `m-1`
- WHEN it is closed
- THEN one commit with the subject `chore(backlog): close milestone m-1` holds the file's move to the archive

#### Scenario: Git refuses
- GIVEN `auto_commit: true` and a pre-commit hook that fails
- WHEN a card is moved
- THEN the ticket's file is written, no commit is made and the page shows "written but not committed"

### WEB-019: Checklists on a ticket
Status: approved
A ticket's page SHALL let a person tick and untick each acceptance criterion and Definition of Done item, add one and remove one, writing what `task edit` writes for the same item (CLI-011, CLI-015). A click on an item of a ticket whose file changed after it was shown SHALL be refused with nothing written, and the page SHALL then show the items as they are. Checkboxes in rendered text SHALL be read-only.

#### Scenario: Changed on disk
- GIVEN a ticket page showing Definition of Done items #1 A and #2 B, and #1 is removed in an editor
- WHEN the box of #1 is clicked before the page has updated
- THEN no file is written and the page shows #1 B

### WEB-020: Composite releases
Status: approved
The page of a system's unreleased changes SHALL show the system's composite releases (REL-006), each with its name, its file and the versions it lists with the tag each takes, as `release show` gives them, and with a link to each version's release page when that release is made. A file that cannot be read SHALL be shown with the reason. A system without a `tag` pattern SHALL show its composite releases too.

#### Scenario: A platform release
- GIVEN `releases/2026-q4.toml` listing `worker = "1.0.0"`, which is released, and `ghost = "0.1"`, a system devkit does not know
- WHEN the system's release page is opened
- THEN `2026-q4` is shown with `worker 1.0.0`, its tag and a link, and `ghost 0.1` as written

### WEB-021: Checking the repository
Status: approved
The web UI SHALL have a page that lists what `check` finds (CHECK-001) in the selected systems, grouped by file, each with its severity, line, rule and message, and linking to the item or commit it is about. Errors and warnings SHALL each be possible to hide. A revision given on the page SHALL add the findings about the commits after it (CHECK-008), and the page SHALL show git's reason when it does not know the revision. The page SHALL also show the matrix between two item kinds (TRACE-002) from the items of the selected systems, with its gaps marked, only the gaps when asked, and `future` requirements when asked. Neither SHALL write a file.

#### Scenario: An unknown revision
- GIVEN a repository with one error in a file
- WHEN commits since `nope` are asked for
- THEN the error in the file is listed and git's reason is shown beside the field

### WEB-022: Renumbering
Status: approved
The pages of a ticket, a requirement and an ADR, and a finding about one that shares its ID (CHECK-003), SHALL offer to renumber the item (IDS-003). Before anything is written the page SHALL show the new ID, the file's new name, the files whose references change and, for a shared ID, the files and lines that are left unchanged, each file of which can be chosen to change as well. Confirming SHALL write and commit what `renumber` with those files writes and commits (IDS-005), open the item under its new ID and list the references left unchanged. When the plan is another one than was shown, nothing SHALL be written and the page SHALL show the plan as it is.

#### Scenario: Two tickets with one ID
- GIVEN two files with the ticket `TASK-3`, and `TASK-1` depending on `TASK-3`
- WHEN one of them is renumbered from its finding with `TASK-1`'s file chosen
- THEN that ticket is `TASK-4`, `TASK-1` depends on `TASK-4`, and the other ticket is unchanged

#### Scenario: Changed on disk
- GIVEN the dialog shows what renumbering changes
- WHEN one of those files changes before it is confirmed
- THEN no file is written and the dialog shows the reason and the plan as it is
