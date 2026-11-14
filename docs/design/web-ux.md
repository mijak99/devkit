# Web UI: UX
Specs: WEB-001, WEB-002, WEB-003, WEB-004, WEB-005, WEB-006, WEB-007, WEB-008, WEB-009, WEB-010, WEB-014

What a person sees and does in the UI that `devkit serve` opens: the board, search, item pages and settings. The server side is in [web.md](web.md).

## Starting

`devkit serve` always prints the address to open (`http://127.0.0.1:<port>/`), and also opens it in the default browser when the system's `backlog/config.yml` says `auto_open_browser: true`; `--no-open` keeps the browser closed. The port is `default_port` from `config.yml`, or `--port`; when that port is taken, the next free one is used and printed, so `serve` never stops for a busy port. The page is served on 127.0.0.1 only. Ctrl+C stops it.

## Layout

A bar across the top holds, left to right: **Board**, **Planning** and **Search** links, the search box, the system filter (only when the repository declares more than one system), **New ticket**, and the message line. Below it a filter row holds the ticket filters. The address bar follows the view (`#/board`, `#/planning`, `#/search?q=…`, `#/item/<system>/<kind>/<id>`), so Back, Forward, reload and bookmarks work.

## System filter

- With several systems, a **Systems** dropdown of checkboxes, plus **All**, picks one, several or all systems. It applies to the board and to search. It opens on the system containing the working directory, else the first declared, and the choice is kept per browser.
- Each item's system is shown wherever more than one system is declared: board lanes are headed by their system, search results and relations print `system:ID`, as the CLI does. With one system nothing about systems is shown.
- An item page shows all of the item's relations, whatever the filter: hiding a relation because its end sits in another system would make the trace look complete when it is not.

## Ticket filters

- **Status**, **Label**, **Milestone**, **Assignee** and **Priority**, each a dropdown with **Any** and the values the selected systems' tickets use (statuses also include the configured ones). Values match ignoring case.
- Filters combine: a ticket is shown only when it matches every filter set. **Clear filters** appears when any is set.
- They apply to the board (non-matching cards are hidden and column counts show the shown cards) and to search (setting one limits results to tickets). The choice is kept per browser.

## The board

- With one system selected there is one board. With several, each system gets its own lane, a row of its columns headed by the system name, since each system has its own statuses and order. Cards move only within their own lane.
- One column per configured status, in `config.yml` order, headed by the status and its ticket count. Tickets whose status is not configured get a trailing column of their own, so nothing disappears.
- Cards show the ID, title, priority, labels, assignee and acceptance-criteria progress (`2/5`). Within a column, cards are ordered by `ordinal`, then priority, then ID, as Backlog.md orders them.
- By default the board shows the active tickets (`backlog/tasks`). **Show completed** and **Show archived** add the tickets in `backlog/completed` and the archive to their status columns, dimmed and marked `completed` or `archived`; they open and edit like any other ticket. The choice is kept per browser. Done is a status, not a place: a Done ticket stays in the Done column until `backlog cleanup` moves it to `backlog/completed`; the toggles explain this, and say so when they find nothing.

## Moving tickets

- Dragging a card to another column changes its status only. It lands where the column's order puts it: after the cards placed by hand, by priority and ID. Changing the status in the edit panel does the same.
- Dragging a card within its column changes its order only. Only that card, and cards above it never placed by hand, are written.
- Keyboard and touch: the edit panel has a status field and Move up / Move down buttons that do the same.
- A move is saved at once. If it is refused (the file changed, or a write failed) the card returns to where it was and the message is shown.

## Creating and editing

- **New ticket** opens the edit panel empty; only the title is required. With several systems selected, the panel starts with a **System** choice, which also sets the statuses offered. Status defaults to the configured default; the Definition of Done defaults are added as `task create` adds them.
- Clicking a card opens the edit panel beside the board; its **Open page** link leads to the ticket's item page with every field the CLI edits: title, status, labels, assignee, milestone, dependencies, description, acceptance criteria (check, uncheck, add), implementation plan, notes (edit, or append without touching earlier text), final summary.
- **Save** writes all changed fields in one operation and closes the panel; **Cancel**, Esc or a click outside the panel closes it without saving, asking first when there are unsaved changes. The panel's title, its unsaved mark and the buttons stay in view while the form scrolls.
- Server messages appear in the panel as the CLI states them ("unknown status `Bogus`; statuses: …").

## Archiving

Tickets are archived, not deleted. **Archive** in the edit panel moves the ticket's file to `backlog/archive/tasks` and closes the panel; a message says how to find it again. With **Show archived** on, an archived ticket's panel offers **Unarchive**, which moves it back to `backlog/tasks`. The CLI does the same with `task archive` and `task unarchive`.

## Changes made elsewhere

- Edits from the CLI, an editor or `git pull` appear on the open board within about a second, without a reload.
- If the ticket open in the panel changes on disk, a notice says so; the form keeps the person's edits.
- Saving a ticket whose file changed since the panel opened is refused. The panel then shows the current version from disk next to the person's edits, with **Use current** (discard mine) and **Keep editing** (re-apply mine on top of the current version, then save again).

## Search

- Typing in the search box shows the **Search** view, updating as the person types; Enter does the same at once.
- It searches tickets (active, completed and archived), requirements, ADRs and design documents of the selected systems. A **Kind** dropdown narrows it to one of them. Every word must appear, in any order, ignoring case, in the item's ID, title or text: a ticket's file, a requirement's section, an ADR's or design document's file.
- Each result shows its kind, `ID` (or `system:ID`), title, a dimmed `completed` or `archived` mark where it applies, and the line with the first match, the words highlighted. Items whose title matches come first, then by kind (tickets, requirements, ADRs, design documents), then by ID. At most 200 results are shown, with the total count.
- An empty search box with filters set lists every matching ticket, so the search view doubles as a filtered ticket list.
- A result opens the item's page.

## Item pages

- The heading shows the kind, `ID` (or `system:ID`), title, and the file and line it comes from. For a ticket: its status, location and an **Edit** button opening the edit panel; for a requirement: its status.
- **Relations** list every relation of the item, outgoing first then incoming, grouped by the name as seen from the item: `blocked by`, `covered by`, `verified by`, `implemented by`… Each related item shows its kind, ID and title and links to its own page. A reference that names no item is shown as written, marked "not found". Commits from the git history are included, as `trace` includes them; a commit's page shows its message.
- **Content** shows the item's text: a ticket's file, a requirement's section from its heading to the next requirement, an ADR's, design document's or test file's whole text. Markdown is rendered: headings, lists, checklists (read-only boxes), tables, code and links, with a ticket's frontmatter as a code block. HTML in the file shows as text and HTML comments are hidden. Other items' IDs and relative links to item files lead to their pages. A `mermaid` code block is drawn as a diagram in the page's light or dark theme; one that does not parse shows its text with the error beneath. A **Source** button beside the heading shows the text as written, wrapped, and **Rendered** goes back; the choice is kept per browser. Test files and commit messages are always shown as written.
- An item with relations shows a **graph** of them at the top of the Relations column: the item and each related item as a node, with one arrow per relation from the item, labelled with the name the list uses. Clicking a related item's node opens its page. At most 25 related items are drawn; "N more in Relations" beneath the graph counts the rest. It follows the light or dark theme. An item without relations has no graph.
- On wide screens relations sit beside the content; on narrow ones above it.
- The page refreshes when its file changes on disk.

## Settings

- **Settings** in the top bar, after **Search**, opens `#/settings`. It has two parts: the selected system's Backlog.md settings, saved to its `backlog/config.yml` and milestone files, and the repository's settings, saved to `devkit.toml`.
- With several systems, a **System** dropdown heads the first part; it opens on the first system the filter selects.
- **Statuses**: one row per status in board order, each a text field with **Move up**, **Move down**, **Remove** and a **Default** choice; **Add status** below.
- **Labels**: one text field per label with **Remove**; **Add label**.
- **Milestones**: one row per active milestone, its ID fixed and its title editable, with **Archive**, which moves the file to `backlog/archive/milestones`; **Add milestone** takes the next free `m-N`. Assigning tickets to milestones and following their progress is the planning view ([planning-ux.md](planning-ux.md)).
- **Systems**: one row per system with name, path, tag pattern and test patterns (comma-separated), and **Remove**. An existing system's name is fixed; **Add system** adds a row with every field open.
- **Relation types**: one row per type with name, reverse name, and the kinds it goes from and to. Built-in types are marked `built-in`; editing one saves an override, and **Reset** on an overridden one removes the override. Added types have **Remove**.
- Each section has its own **Save** and **Revert**, enabled once it has changes, and saves only that section. Leaving the page with unsaved changes asks first.
- A refused save keeps the section's edits and shows the reason as the core states it, naming what holds the change back: the tickets still using a status, label or milestone, or the two systems sharing a path.
- Changes on disk refresh sections without unsaved edits. Saving a section whose file changed since it was shown is refused with a **Reload** that discards the section's edits.
