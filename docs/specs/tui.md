---
capability: Terminal UI
code: TUI
---
# Terminal UI

Purpose: a terminal board for viewing, editing and moving tickets, with the same semantics and the same file writes as the CLI and the web board.

## Requirements

### TUI-001: Start
Status: approved
`tui` SHALL open the board in the terminal from the same binary, with no other runtime, and restore the terminal when it ends, whether by quitting, an error or a panic. With several systems it SHALL open on the system given by `--system`, else the one containing the working directory, else the first declared, and a key SHALL switch to the next system. When input or output is not a terminal it SHALL draw nothing, print why to stderr and exit 1.

#### Scenario: Piped output
- GIVEN standard output is a file
- WHEN `tui` runs
- THEN nothing is drawn, the reason is on stderr and the exit code is 1

### TUI-002: Board
Status: approved
The board SHALL show the active tickets of the shown system (and on request the others, TUI-012) in one column per configured status, in `config.yml` order, each headed by its status and the number of tickets shown. Tickets whose status is not configured SHALL get a trailing column. Within a column, cards SHALL be in the web board's order (WEB-002): ordinal, then priority, then ID. A card SHALL show the ID, title, priority, assignee and acceptance-criteria progress. A column longer than the screen and a board wider than the screen SHALL scroll to keep the selected card in view. Text SHALL be cut and padded to the width it takes on the screen, so that wide characters do not overrun a column. The selection SHALL be kept by ticket ID when the board is redrawn after a change. Each column SHALL keep its own selected card and stay scrolled to it while another column is selected; going back to a column SHALL select that card, or the one in its place when it is gone, and a column not visited before SHALL start at its first card. Below 40 columns by 10 rows the board SHALL say that the terminal is too small.

#### Scenario: Wide characters
- GIVEN a ticket titled with Chinese characters longer than its column
- WHEN the board is drawn
- THEN the title is cut with an ellipsis within the column's width

#### Scenario: Back to the column a ticket was moved from
- GIVEN the first card of a column selected, and a next column with more cards
- WHEN the ticket is moved to the next column, where it is last, and the column it came from is selected again
- THEN the first of the cards left there is selected

#### Scenario: Small terminal
- GIVEN a terminal 30 columns wide and 8 rows high
- WHEN the board is drawn
- THEN it says that the terminal is too small

### TUI-003: Move and reorder
Status: approved
Moving the selected ticket to the next or previous column SHALL change its status only and remove its ordinal, writing the same bytes as `task edit -s` (CLI-008, WEB-002). Moving it up or down within its column SHALL place it before the card shown above it or after the card shown below it, among cards of its own kind (TUI-012), writing the moved ticket and only those other tickets whose ordinal must change for the new order to hold. A move that changes nothing, at the first or last card or past the last column, SHALL write nothing. The selection SHALL follow the ticket. A ticket in the trailing column of an unlisted status SHALL be reorderable there, though no ticket can be moved into one. A move the files refuse SHALL leave the board as it was and show the reason.

#### Scenario: First reorder in a column without ordinals
- GIVEN a column whose tickets have no ordinal and the second card selected
- WHEN it is moved up
- THEN only that ticket's file is written and it is first

#### Scenario: Move at the top
- GIVEN the first card of a column selected
- WHEN it is moved up
- THEN no file is written

#### Scenario: Move to a status the configuration does not list
- GIVEN a ticket in the last configured column and a trailing column of an unlisted status
- WHEN it is moved into the trailing column
- THEN no file is written and the message names the unknown status

#### Scenario: Reorder in an unlisted column
- GIVEN two tickets in a trailing column of an unlisted status
- WHEN the first is moved down
- THEN the order of the two is swapped and the message shows no error

#### Scenario: Same bytes as the CLI
- GIVEN a ticket in "To Do"
- WHEN it is moved to the next column and, in a copy of the repository, `task edit -s` sets that status
- THEN both files are byte-identical apart from `updated_date`

### TUI-004: Ticket view
Status: approved
Opening the selected ticket SHALL show, scrollable and full screen, its ID, title, status, priority, labels, assignees, milestone, planned release, blockers, description, acceptance criteria with their checked state, plan, notes and final summary, until it is closed. The description, plan, notes and final summary SHALL be shown as rendered Markdown: headings, bold, italic and struck text, bulleted, numbered and task lists, tables, code, block quotes, rules and links, with a link's or image's address after its text when the two differ. A line break in the text SHALL stay a line break. HTML SHALL be shown as text and HTML comments hidden. A list item, quote or code line that wraps SHALL keep its indentation. A table wider than the view SHALL wrap the text within its cells, and one with too many columns for that SHALL be shown as written, so that a narrow view cuts no cell's text. A section holding only comments SHALL be left out, and one whose Markdown shows nothing else SHALL be shown as written.

#### Scenario: Table
- GIVEN a description holding a table whose cells are longer than a 40-column terminal can show on one line
- WHEN the ticket is opened
- THEN the columns stay aligned and each cell's text continues below within its column

#### Scenario: HTML in the text
- GIVEN a description holding `task edit <id>` and an HTML comment
- WHEN the ticket is opened
- THEN `<id>` is shown and the comment is not

### TUI-005: Edit and create
Status: approved
From the board or the ticket view a person SHALL be able to edit a ticket's title, status, priority, labels, assignees, milestone, blockers (LINK-003) and planned release, each by a one-line prompt holding the current value, with status, priority and release chosen from their allowed values, and its description, plan, notes and final summary in the editor named by `VISUAL` or `EDITOR`. A person SHALL be able to add an acceptance criterion or a Definition of Done item and to remove one chosen from the ticket's, the others being renumbered as CLI-011 says. A person SHALL be able to create a ticket from a title; whichever column is selected, it takes the system's default status (`default_status` in `backlog/config.yml`), as `task create` without a status does. The selection SHALL move to it when the board shows it. Every write SHALL go through the same core operations as `task edit` and `task create`, so the same change yields the same file content (WEB-004). A prompt SHALL take every character the keyboard types, including those typed with AltGr. The editor named by `VISUAL` or `EDITOR` SHALL be read as a command: words separated by spaces, a double-quoted part kept whole, and a value that names an existing file taken as the program alone. The text SHALL go to a file with a name that cannot be guessed, a plain text file when the editor is Windows Notepad, so that typed Markdown is saved as typed, and a Markdown file otherwise; that file SHALL stay, with its path shown, when the editor ends with an error or the text could not be saved. A value the core refuses SHALL write nothing and show the core's message.

#### Scenario: New ticket while another column is selected
- GIVEN a default status of `To Do` and the `Done` column selected
- WHEN a ticket is created from a title
- THEN it is in `To Do` and selected

#### Scenario: Planned release
- GIVEN planned releases `0.4.0` and `0.5.0` and the made release `0.3.0`
- WHEN a person edits the release of a ticket in none
- THEN `0.5.0`, `0.4.0` and none are offered

#### Scenario: Removing a criterion
- GIVEN a ticket with acceptance criteria 1, 2 and 3
- WHEN criterion 2 is chosen for removal
- THEN the ticket has two, numbered 1 and 2, as `task edit --remove-ac 2` leaves it

#### Scenario: Empty title
- GIVEN the title prompt
- WHEN the text is cleared and saved
- THEN no file is written and the message says the title is empty

### TUI-006: Search and filter
Status: approved
A person SHALL be able to type words that narrow the board to the tickets whose ID, title or text hold every word, ignoring case, and to set a label, assignee, milestone, priority or release filter that narrows it to the tickets matching all filters set. Words and filters SHALL combine and use the matching of `search` (CLI-009, WEB-006). The columns SHALL keep showing, with the number of tickets shown, and the words and filters in force SHALL be shown on the board until cleared. Moving a ticket within a column while the board is narrowed SHALL place it relative to the cards shown (TUI-003).

#### Scenario: Words and a filter
- GIVEN tickets where two hold "lock", one of which is labelled `fix`
- WHEN the words "lock" and the label `fix` are set
- THEN only the labelled one is shown, and clearing the filter shows both

#### Scenario: Release filter
- GIVEN tickets in releases `0.9.0` and `0.10.0` and one in no release
- WHEN a person filters on release
- THEN `0.10.0` is offered before `0.9.0`, and choosing it shows only the tickets in that release

#### Scenario: Nothing matches
- GIVEN words that no ticket holds
- WHEN they are entered
- THEN every column is empty and a line says no ticket matches

### TUI-008: Colour
Status: approved
The board SHALL colour with the terminal's named colours, not fixed RGB values, so that it follows the terminal's theme: columns by role (the first status, the last, those between, and statuses the configuration does not list), priority marks, completed acceptance criteria and the ticket view's headings, and messages (errors, confirmations). When the environment variable `NO_COLOR` is set and not empty, it SHALL use no colour and keep bold and reverse video, so nothing depends on colour alone.

#### Scenario: Colour by role
- GIVEN a board with columns To Do, In Progress and Done
- WHEN it is drawn
- THEN the first column's heading is blue, the middle one's yellow and the last one's green

#### Scenario: NO_COLOR
- GIVEN `NO_COLOR` set to `1`
- WHEN the board is drawn
- THEN no cell has a foreground or background colour, and the selected card is still in reverse video

### TUI-010: Auto-commit
Status: approved
When the shown system's `backlog/config.yml` sets `auto_commit: true` and the system is in a git repository, every write the board makes (a move, a field edit, a new ticket, a text, an archived ticket) SHALL be committed as CLI-010 commits the CLI's writes: only the files it wrote, with the subject `chore(backlog): update <ID>` (`create <ID>` for a new ticket, `archive <ID>` or `unarchive <ID>` for one archived or brought back) and a `Task: <ID>` trailer, skipping git's hooks when `bypass_git_hooks` is true. A reorder that rewrites the ordinals of other tickets SHALL commit those files with the moved ticket's. When git refuses the commit the files SHALL stay written and the board SHALL show a warning. With `auto_commit` off nothing SHALL be committed.

#### Scenario: A move is committed
- GIVEN `auto_commit: true`, a git repository and an unrelated file staged
- WHEN a ticket is moved to the next column
- THEN one commit holds the ticket's file alone, with subject `chore(backlog): update TASK-1` and `Task: TASK-1`, and the unrelated file is still staged

#### Scenario: Git refuses
- GIVEN `auto_commit: true` and a pre-commit hook that fails
- WHEN a ticket is moved
- THEN the ticket's file is written, no commit is made and the board shows "written but not committed"

### TUI-011: Web board beside the terminal board
Status: approved
`tui --serve` SHALL also serve the web board on 127.0.0.1 as `serve` does (WEB-001), on `--port` or else the configured `default_port`, moving on to a free port when it is busy. It SHALL show the board's address at the right end of the last line for as long as the board runs, whenever the terminal is wider than the address, and SHALL open the browser only with `--open`. The web board SHALL stop when the terminal board does. Without `--serve` nothing SHALL be served, and `--port` and `--open` SHALL be usage errors.

#### Scenario: Address in the footer
- GIVEN `tui --serve` and the web board bound at `http://127.0.0.1:7777/`
- WHEN the board is drawn on a terminal 100 columns wide
- THEN the last line ends with `http://127.0.0.1:7777/`, and the keys of the mode stay at its left, cut where the address begins

#### Scenario: Without --serve
- GIVEN `tui` without `--serve`
- WHEN the board is drawn
- THEN the last line holds no address

### TUI-009: Relationships
Status: approved
The ticket view SHALL offer a view of the ticket's relationships, built from the same model as the web page's graph (WEB-014): the ticket in a box in the middle, items that come before it in the order work happens or point at it on the left, items that come after it or that it points at on the right, and an arrow to or from each labelled with the relation type's name. Each related item SHALL show its ID, its title and, for a ticket, its status; a ticket in its system's last configured status SHALL be marked as done and a reference that names no item as not found. At most 25 related items SHALL be drawn and the others counted. When the width leaves less than 16 characters for the labels of either side, the relations SHALL be listed instead, one per line with its direction. A ticket without relations SHALL say so. The view only shows; it has no other effect.

#### Scenario: Ticket with a blocker
- GIVEN `TASK-2` with `dependencies: [TASK-1]` and `TASK-1` in the last status
- WHEN `TASK-2`'s relationships are shown on a wide terminal
- THEN `TASK-1` stands left of `TASK-2`'s box on a `blocks` arrow, marked as done

#### Scenario: Narrow terminal
- GIVEN the same ticket and a terminal 60 columns wide
- WHEN its relationships are shown
- THEN they are listed, `← blocks TASK-1 …` for the blocker

#### Scenario: Many relations
- GIVEN a ticket related to 30 items
- WHEN its relationships are shown
- THEN 25 are drawn and "5 more not drawn" is shown beneath

### TUI-007: Changes on disk
Status: approved
Changes made to the files while the board is open SHALL appear within about a second (a test file added or removed within about three), without restarting it, including a change made while the board was opening. A key press SHALL NOT wait for the check for changes, and the check SHALL NOT repeat the walk behind a `tests` pattern more often than every 3 seconds. A field or description write based on a file that changed since it was read SHALL be refused, with the reason shown and the board reloaded. A move SHALL be applied to the file as it is on disk. When a refused description edit has text from the editor, the text SHALL be kept in a file whose path is shown.

#### Scenario: Edited elsewhere
- GIVEN the board open and a ticket's file then changed by another program
- WHEN the board next polls
- THEN the board shows the change

#### Scenario: Check on its own thread
- GIVEN the board open and a new repository stamp not yet received
- WHEN the board ticks without one
- THEN it does not read the files or reload

#### Scenario: Stale description
- GIVEN a description opened in the editor and the ticket file changed meanwhile
- WHEN the editor closes
- THEN nothing is written and the path of a file with the edited text is shown

### TUI-012: Archive
Status: approved
From the board or the ticket view a person SHALL be able to archive a ticket and to bring an archived one back, writing the same files and making the same commit as `task archive` and `task unarchive` (CLI-007, TUI-010). A person SHALL be able to show and hide the system's completed and archived tickets; shown, they SHALL be in their status columns, each saying which of the two it is, and be searched, filtered, opened and edited as the others are. While they are shown the board SHALL say so, and when there are none it SHALL say that. Moving a ticket up or down SHALL place it among the shown tickets of its own kind: active, completed or archived.

#### Scenario: Archive and bring back
- GIVEN an active ticket selected on the board
- WHEN it is archived, completed and archived tickets are shown, and it is brought back
- THEN its file is in `backlog/tasks` with its content unchanged

#### Scenario: Reorder beside an archived ticket
- GIVEN a column showing `TASK-1`, an archived ticket and `TASK-2`, in that order
- WHEN `TASK-2` is moved up
- THEN it is placed before `TASK-1`, and the archived ticket's file is not written

### TUI-013: Tick checklist items
Status: approved
From the board or the ticket view a person SHALL be able to tick and untick the ticket's acceptance criteria and Definition of Done items, chosen from a list that shows which are ticked and stays open for the next one. Each tick SHALL write what `task edit` writes for the same item (CLI-011, CLI-015) and be committed as other edits are (TUI-010). When the ticket's file changed after the list was shown, the tick SHALL be refused with nothing written and the view reloaded (TUI-007).

#### Scenario: Two ticks in a row
- GIVEN a ticket with one unticked criterion and one unticked Definition of Done item
- WHEN the list is opened and both are chosen, one after the other
- THEN both are ticked in the file and the list is still open

### TUI-014: Find every kind
Status: approved
A person SHALL be able to type words and get a list of the tickets, requirements, ADRs and design documents of the shown system that `search` finds for them, in its order (CLI-009), each with its kind and the line that matched. Choosing a result SHALL open it: a ticket in the ticket view, where it can be edited (TUI-005), any other item as its rendered text, read only. Closing it SHALL return to the list, and closing the list to the board, whose own words and filters are unchanged. The list and an open item SHALL follow changes on disk (TUI-007).

#### Scenario: A requirement named in a ticket
- GIVEN a requirement `WEB-006` and tickets naming it
- WHEN `web006` is searched for and the first result is opened
- THEN the text of requirement `WEB-006` is shown

### TUI-015: Planning
Status: approved
The terminal UI SHALL have a planning view beside the board, each opened with one key and named in the top line. It SHALL show the columns of WEB-011 for the shown system, by milestone or by planned release, with each column's progress and each card's status, narrowed by the board's words and filters. Its columns SHALL keep their selected card as the board's do (TUI-002), by milestone and by release separately. Moving a card to another column SHALL change only its milestone or release, as WEB-011 says, and every edit of TUI-005, TUI-012 and TUI-013 SHALL work on the selected card. A person SHALL be able to create, rename and close a milestone, promote one to a planned release (REL-020) and plan a release (REL-015), with the version filled in as REL-021 says. Closing SHALL ask first. A title that changed on disk after its prompt opened SHALL NOT be overwritten. Every write SHALL give the files the content the same operation gives in the web UI, and be committed as WEB-018 says; a refused one SHALL change nothing and show the reason. Without a `tag` pattern the view SHALL show the reason and stay by milestone.

#### Scenario: Assigning a ticket
- GIVEN a ticket in `m-1` and the planning view by milestone
- WHEN the ticket is moved to the next column, `m-2`
- THEN its file gets `milestone: m-2` as `task edit --milestone m-2` writes it, and it is selected there

#### Scenario: Closing an unfinished milestone
- GIVEN a milestone that an unfinished ticket names
- WHEN it is closed and the question is answered with yes
- THEN nothing is written and the message names the ticket

### TUI-016: Releases
Status: approved
The terminal UI SHALL have a releases view that lists, for the shown system, the unreleased changes with the suggested version, the planned releases, the made ones and the composite ones (REL-006), and opens each with what WEB-012 and WEB-020 show for it. A planned release's goal, version and draft notes SHALL be editable there, the notes in the editor (TUI-005), with the same content written as `release plan` writes; an edit of a plan that changed since it was opened SHALL be refused and text from the editor kept in a file. A person SHALL be able to make a release from the unreleased changes or a planned one, with the same result as `release create` (REL-011, REL-019): the version is asked for with the suggested one filled in, or is the plan's; the notes are written in the editor, starting from the draft ones or else the generated ones; and a question, answered no unless yes is chosen, SHALL name the commit and the tag, the tickets that lose or get the release, any warning, and that nothing is pushed. When any of these changed after the question was shown, nothing SHALL be made. What `release create` refuses SHALL be refused before the notes are written. After a release is made its page SHALL say what WEB-012 has the web page say. While the list or a page is read the view SHALL say so and keep what it showed. Notes written for a release that was not made SHALL be offered again, and the question SHALL say when the draft or generated notes have changed since.

#### Scenario: Making a planned release
- GIVEN a planned release `0.2.0` with an unfinished ticket, and unreleased commits
- WHEN it is made, the notes are saved in the editor and the question is answered with yes
- THEN the tag `v0.2.0` holds those notes, the ticket has no release, and the page gives the command that pushes the tag

#### Scenario: A commit made meanwhile
- GIVEN the question to make `0.2.0` on commit `a1b2c3d`
- WHEN another commit is made and the question is then answered with yes
- THEN no tag is made and the message says that the repository changed

### TUI-017: Checking and renumbering
Status: approved
The terminal UI SHALL have a check view with what WEB-021 has the web page show for the shown system: the findings of `check` grouped by file, all or only errors, with those about the commits after a revision when one is given and git's reason when it does not know it; and the matrix between two item kinds, with its gaps marked, only the gaps when asked, and `future` requirements when asked. Choosing a row SHALL open the item or commit it is about, also when the item's ID is shared. While either is read the view SHALL say so and keep what it showed. A ticket, a requirement and an ADR SHALL be possible to renumber from the board, from the open item and from a finding about a shared ID, with the question, the choice of files, the refusal when the plan is another one than was shown, and the written result that WEB-022 gives the web. A ticket whose ID is shared SHALL be opened as text, without the keys that edit it.

#### Scenario: Two tickets with one ID
- GIVEN two files with the ticket `TASK-3`, and `TASK-1` depending on `TASK-3`
- WHEN the finding's ticket is renumbered without `TASK-1`'s file ticked
- THEN that ticket is `TASK-4`, `TASK-1` still depends on `TASK-3`, and the reference left unchanged is listed with its file and line

### TUI-018: Settings
Status: approved
The terminal UI SHALL have a settings view that lists what WEB-009 lets a person edit, the shown system's statuses with the default one, labels and milestones, and the repository's systems with their path, tag pattern and test patterns and its relation types, each under the file it is kept in. Statuses, labels, milestones, systems and relation types SHALL be possible to add, edit and remove there, statuses to put in order, one of them to make the default, and a changed built-in relation type to set back. An existing system and a built-in relation type SHALL keep their name, and a built-in relation type SHALL NOT be removed. Each change SHALL be written and committed at once, with the content and the refusals a save on the web's settings page gives (WEB-009, WEB-018). A refused text SHALL stay in the prompt with the whole reason shown. A change of a file that changed after it was shown SHALL be refused, and the view SHALL then show the file as it is.

#### Scenario: Renaming a status in use
- GIVEN a ticket with status `Review`
- WHEN `Review` is renamed to `Checking`
- THEN no file is written, the reason names the ticket, and the prompt still holds `Checking`

### TUI-019: Paging keys
Status: approved
In every list, column of cards and scrollable text of the terminal UI, Home and End SHALL go to the first and last entry or line, and PgDn and PgUp SHALL move by a screen, stopping at the last and first. In a dialog with text above its options these keys SHALL scroll that text and leave the chosen option as it is. In a one-line prompt Home and End SHALL move the cursor to the start and end of the text.

#### Scenario: A column longer than the screen
- GIVEN a column of 10 cards on a screen that shows 6, with the first selected
- WHEN PgDn is pressed twice
- THEN the 7th card is selected after the first press and the 10th after the second

#### Scenario: A question longer than the screen
- GIVEN the question to make a release, with No chosen
- WHEN End is pressed
- THEN the end of the question is shown and No is still chosen

### TUI-020: Scrolling to the selection
Status: approved
A list or column of cards longer than the screen SHALL scroll up or down only when the selection moves to an entry that is not whole on the screen, and then no further than it takes to show that entry. A heading directly above an entry counts as part of it when both fit. A list SHALL NOT leave room below its last entry while entries above are hidden. A board or planning view wider than the screen SHALL scroll sideways to the selected column by the same rules.

#### Scenario: Up from the last card
- GIVEN a column of 10 cards on a screen that shows 6, with the last selected and the 5th at the top
- WHEN Up is pressed 5 times
- THEN the 5th card is selected and the column has not scrolled
- AND pressing Up once more selects the 4th card and shows it at the top
