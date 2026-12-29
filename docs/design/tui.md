# Terminal UI
Specs: TUI-001, TUI-002, TUI-003, TUI-004, TUI-005, TUI-006, TUI-007, TUI-008, TUI-009, TUI-010, TUI-011, TUI-012, TUI-013, TUI-014, TUI-015, TUI-016, TUI-017, TUI-018, TUI-020

How `devkit tui` is built. What the user sees and presses: [tui-ux.md](tui-ux.md), [tui-views-ux.md](tui-views-ux.md), [tui-settings-ux.md](tui-settings-ux.md) and [repository-check-ux.md](repository-check-ux.md). The choice of library: [ADR 0021](../adr/0021-terminal-ui-on-ratatui.md).

## Shape

`devkit-tui` depends on core and index, not on the web crate. It draws with `ratatui` over `crossterm` and runs one loop on one thread: wait for a key for up to 300 ms, apply it, then reload when a newly received repository stamp differs, then redraw. A second thread takes the stamp (below).

The code is three layers:

- **model**: `App` holds the opened workspace, the shown system, the selection by ticket ID, the search words and filters, the shown view (`Tab`, named in the top line), what is open in it (`View`: nothing, results, ticket, item or release) and the prompt or choice above it. It knows nothing of the terminal.
- **update**: `App::key(key) -> Effect` changes the model, performs the writes through core, and returns what is left to do outside it: nothing, run the editor, or quit. What waits longest for git (reading the releases view's list and pages and the check view's lists, making the tag) is queued instead, and `App::work`, called after each draw, does it, so the screen first says that it is reading.
- **view**: `draw(&App, &mut Frame)` renders the model and returns nothing. Where a list is scrolled to depends on how much of it fits, which only drawing knows, so the view works it out from the selection and the position at the last draw, and leaves it in the model for the next (TUI-020). One function does this for every list.

Tests drive `key` with scripted keys on a temporary repository, assert on the files written, and draw into ratatui's `TestBackend` to assert on the text of the board.

## Reading

The workspace is opened through the index like every command ([index.md](index.md)). The board's tickets, their order, filters and search come from core:

- `tickets::order`, the board order shared with the web board;
- `planning::columns`, the planning columns shared with the web's planning page (TUI-015). They fill the same `App::cols` the board uses, so the selection, moving between columns and the editing keys work alike;
- `search::Filter` and `search::Query`, the matching of `search` ([web.md](web.md#search)); the board keeps the tickets of the shown system among the hits. `F` runs the same query over every kind (`App::found`) and again on each reload; `search::content` gives the text of an item that is not a ticket.

The check view reads `check::check` on the board's workspace, and the matrix on one opened for it with the commits in it (`add_history`), as the CLI's `matrix` does. A row keeps what tells its item apart (`Place`: system, kind, ID, file and line), because an ID can be shared and the workspace is read again meanwhile.

## Writing

Every write is a core operation returning file changes for `Workspace::write_all`, which refuses a file that changed since it was read (TUI-007):

- `tickets::edit` and `tickets::create` for fields and new tickets;
- `tickets::archive` for archiving and bringing back;
- `settings::add_milestone`, `rename_milestone` and `close_milestone`, and `plans::promote`, `edit` and `save`, for planning;
- `plans::edit` and `releases::create` for releases. `releases::preview` runs the same checks as `create` and gives what the question says; it runs again when the question is answered, and a difference stops the release (TUI-016);
- `settings::save_backlog` and `save_devkit`, and the milestone functions above, for settings. The list keeps the text of `config.yml` and `devkit.toml` it was read from, a prompt keeps that of when it opened, and the write goes against it (TUI-018);
- `renumber::offer` and `apply` for renumbering. The plan is worked out again when the question is answered, and another plan than the one shown writes nothing (TUI-017);
- `tickets::move_ticket(ws, sys, item, status, after, before)` for moves. The web server's move route calls the same function, so the web board and the terminal board write the same bytes (TUI-003, WEB-002). Its input is the target status and, within the column, the ticket it follows or precedes. It reads the files as they are when it runs, so a move lands on top of an edit made elsewhere. Core orders active, completed and archived tickets apart, so the board names the nearest shown card of the ticket's own kind.

A field edit is made on the file as it was when its prompt opened and written against that text, so a file that changed meanwhile is refused (TUI-007). After a write the board commits the files written when the system's `auto_commit` is on, through `tickets::save`, the function the CLI's commands and the web server call too (CLI-010, WEB-018, TUI-010). A move that respaces other tickets' ordinals commits all the files it wrote, under the moved ticket's ID. A commit git refuses is shown as an error and the files stay written.

## Changes on disk

`Workspace::change_stamp(root)`, the hash over `devkit.toml`, the settings files, the release files (`backlog/releases/`, `releases/`) and every source file's path, modification time and size, serves the web server's change notification and the terminal board's poll alike. A thread started by `run` takes it every 300 ms and sends it over a channel ([ADR 0024](../adr/0024-change-check-off-the-key-thread.md)), so a slow walk never delays a key. A reload made by a key (a refused write) still reads the workspace on the key thread. The board takes the latest received (`App::tick_with`; `tick` takes it itself, for tests) and reloads the workspace, restoring the selection by ID, when it differs. `run` also sets the 3 s cache of file walks, as `bind` does. The stamp is taken before the files are read, when the board opens and on every reload, so a change made while they are read leaves the stored stamp different from the files and the next comparison loads it.

## The editor

For an edit of the description, plan, notes or final summary the terminal is restored, the text is written to a file made for it in the temporary folder, with a name that cannot be guessed, and the editor named by `VISUAL`, else `EDITOR`, else `notepad` on Windows and `vi` elsewhere, runs with it; the board then takes the terminal back. The value is read as a command: words split at spaces outside double quotes, and a value that names an existing file is the program alone, so a path with spaces needs no quotes. The file ends in `.md`, or `.txt` for Notepad, which shows a `.md` file formatted and saves typed Markdown symbols escaped. Text that comes back unchanged writes nothing. Changed text goes through `tickets::edit` with the file as it was when the editor opened. The file is removed once its text is saved or unchanged; if the ticket changed meanwhile, or the editor ended with an error, the write is refused or skipped and the file stays, its path shown.

## Text width

`text.rs` measures, cuts, pads and wraps text in terminal cells with `unicode-width`: a wide glyph takes two cells and a combining mark none. The board's cards, the relationship picture and the ticket view's wrapping all use it, so no layout counts characters. Wrapping keeps a line's leading spaces on each piece and breaks a word longer than the line.

## Ticket view lines

`ticket_lines` returns parts that do not depend on the width: a line of styled pieces (title, field, section heading, checklist item), or the Markdown of a free-text section. `wrapped` lays them out to the width of the screen on each draw, so a resize needs no reload. `view.rs` maps a piece's face to a style; the face comes from how the piece was made, not from what it says, so text in a description never looks like a section heading.

`markdown.rs` turns `pulldown-cmark` events (the parser of the web board, [ADR 0018](../adr/0018-markdown-rendered-on-the-server.md)) into wrapped rows: a container (list item, quote) adds to the prefix of the lines in it, a soft line break ends the line, and a table gets columns as wide as their text, the widest shrunk until they fit, or its source lines when a column would get under 5 cells.

## Relationships

The picture is `devkit_core::star::star`, the model the web page's graph is also built from (WEB-014, [ADR 0022](../adr/0022-relationship-graph-model-in-core.md)): which related items are drawn, the lifecycle direction and name of each arrow, the 25-item limit, and whether a ticket counts as done. `graph.rs` in this crate only lays it out: the rows of text with a tone per piece, in a three-part line (left label and arrow, box, arrow and right label) or, when a side would get under 16 characters, one line per relation. The view maps tones to styles, and the model counts the rows to bound scrolling, so the layout needs no terminal.

## Colour

`view` takes every colour from `App::color`, set from `NO_COLOR` when the board starts: one helper returns a style with the colour, or without it when colour is off, so bold and reverse video are the same either way (TUI-008).

## Web board beside it

The terminal crate does not serve. `tui --serve` is composed in the CLI (`tui` in `serve.rs`): it binds `devkit_web::bind` as `serve` does, runs `Server::run` on a thread, and passes the address to `devkit_tui::run`, which stores it in `App::web`. `view::draw` splits the last line and draws the address right-aligned in its right part, so the keys, messages and the search line use the left part. A message that needs more than that line gets the lines it needs over the whole width, at most half the screen, without the address. The terminal check runs before anything is bound or opened. The thread dies with the process when the board quits. `bind` also sets the process-wide 3 s cache of file walks ([web.md](web.md)), so under `--serve` a file added or removed shows on the terminal board up to 3 s late; edits to existing ticket files are unaffected. Both UIs write through core and see each other's changes through the change stamp (TUI-007, WEB-018).

## Terminal state

Raw mode and the alternate screen are entered through a guard whose drop and a panic hook restore them, so no exit path leaves the terminal broken (TUI-001). Without a terminal on both input and output the command fails before touching the terminal.

## Where to look

- `crates/devkit-tui/src/`
- `crates/devkit-core/src/tickets.rs` (`order`, `move_ticket`, `MoveError`), `workspace/sources.rs` (`change_stamp`), `star.rs`
- `crates/devkit-cli/src/serve.rs` (`tui`)
