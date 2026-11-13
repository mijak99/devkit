# Web board: UX
Specs: WEB-001, WEB-002, WEB-003, WEB-004, WEB-005

What a person sees and does on the board that `devkit serve` opens. The server side is in [web.md](web.md).

## Starting

`devkit serve` always prints the address to open (`http://127.0.0.1:<port>/`), and also opens it in the default browser when the system's `backlog/config.yml` says `auto_open_browser: true`; `--no-open` keeps the browser closed. The port is `default_port` from `config.yml`, or `--port`; when that port is taken, the next free one is used and printed, so `serve` never stops for a busy port. The page is served on 127.0.0.1 only. Ctrl+C stops it.

## The board

- One board per system. With several systems, a system picker at the top switches between them; the board opens on the system containing the working directory, else the first declared.
- One column per configured status, in `config.yml` order, headed by the status and its ticket count. Tickets whose status is not configured get a trailing column of their own, so nothing disappears.
- Cards show the ID, title, priority, labels, assignee and acceptance-criteria progress (`2/5`). Within a column, cards are ordered by `ordinal`, then priority, then ID, as Backlog.md orders them.
- By default the board shows the active tickets (`backlog/tasks`). **Show completed** and **Show archived** add the tickets in `backlog/completed` and the archive to their status columns, dimmed and marked `completed` or `archived`; they open and edit like any other ticket. The choice is kept per browser. Done is a status, not a place: a Done ticket stays in the Done column until `backlog cleanup` moves it to `backlog/completed`; the toggles explain this, and say so when they find nothing.

## Moving tickets

- Dragging a card to another column changes its status; dropping it between two cards also places it there.
- Dragging a card within its column changes its order only.
- Keyboard and touch: the edit panel has a status field and Move up / Move down buttons that do the same.
- A move is saved at once. If it is refused (the file changed, or a write failed) the card returns to where it was and the message is shown.

## Creating and editing

- **New ticket** opens the edit panel empty; only the title is required. Status defaults to the configured default; the Definition of Done defaults are added as `task create` adds them.
- Clicking a card opens the edit panel beside the board with every field the CLI edits: title, status, labels, assignee, milestone, dependencies, description, acceptance criteria (check, uncheck, add), implementation plan, notes (edit, or append without touching earlier text), final summary.
- **Save** writes all changed fields in one operation and closes the panel; **Cancel**, Esc or a click outside the panel closes it without saving, asking first when there are unsaved changes. The panel's title, its unsaved mark and the buttons stay in view while the form scrolls.
- Server messages appear in the panel as the CLI states them ("unknown status `Bogus`; statuses: …").

## Archiving

Tickets are archived, not deleted. **Archive** in the edit panel moves the ticket's file to `backlog/archive/tasks` and closes the panel; a message says how to find it again. With **Show archived** on, an archived ticket's panel offers **Unarchive**, which moves it back to `backlog/tasks`. The CLI does the same with `task archive` and `task unarchive`.

## Changes made elsewhere

- Edits from the CLI, an editor or `git pull` appear on the open board within about a second, without a reload.
- If the ticket open in the panel changes on disk, a notice says so; the form keeps the person's edits.
- Saving a ticket whose file changed since the panel opened is refused. The panel then shows the current version from disk next to the person's edits, with **Use current** (discard mine) and **Keep editing** (re-apply mine on top of the current version, then save again).

## Out of scope here

Search, filters, item pages and the configuration editor (WEB-006..009) have their own UX sections when they are built.
