# Web workspace: UX
Specs: WEB-002, WEB-003, WEB-005, WEB-006, WEB-007, WEB-008, WEB-011, WEB-015, WEB-019

How the web UI is laid out and how a ticket is read and edited. The page chrome (rail, header, filters), the palette and the ticket reader are specified here; the content of the board, planning, release, search and settings views is in [web-ux.md](web-ux.md) and [planning-ux.md](planning-ux.md).

## Layout

```
+------+--------------------------------------------+
| rail | header: view title · filter chips · New    |
|      +----------------------+---------------------+
| Board|                      |                     |
| Plan |  board / list /      |  ticket reader      |
| Rel. |  results             |  (split view)       |
| Srch |                      |                     |
| Check|                      |                     |
| Sett.|                      |                     |
| ---- |                      |                     |
| sys  |                      |                     |
+------+----------------------+---------------------+
```

- **Rail** (left): Board, Planning, Releases, Search, Check, Settings, then the system switcher (only with several systems, as today). Each entry has an icon and a label. A button collapses the rail to icons; the choice is kept per browser. A **Theme** button cycles System, Light and Dark, kept per browser; System follows the operating system, and diagrams follow the choice too. Below 760px the rail becomes a bottom bar.
- **Header**: the view's title, the filter chips, **New ticket**, and the search button (opens the palette). Messages appear as a toast at the bottom right that disappears after a few seconds; an error stays until dismissed.
- **Filter chips**: **Status**, **Label**, **Milestone**, **Assignee**, **Priority**, **Release** as one row of chips. A set filter shows its value and fills the chip; clicking opens its choices; an **x** clears it. **View** holds **Show completed** and **Show archived**. Chips apply to the board, planning and search as the filter row does today.
- The address bar follows the view as today; a selected ticket adds `?open=<id>` to the board and planning addresses.

## Look

- One set of tokens in the stylesheet: a type scale, a spacing scale, a colour for each status and each priority, a focus ring and a toast style, in light and dark. Components use the tokens only.
- A card shows the ID (muted), the title, a priority mark (coloured edge), labels, the assignee's initials and acceptance-criteria progress as a thin bar. A card in a dimmed state (completed, archived) keeps the existing marks.
- Every control has a visible focus ring and a hover state. Column headings stay in view while a column scrolls; a column scrolls on its own.

## Command palette

- **Ctrl+K** (also **/** outside a field, and the header's search button) opens a palette over the page. It is the quick way to find an item; the search box and **Kind** select are not shown.
- Typing searches as the search view does (WEB-006), with the same filters and system selection. Results show kind, `ID`, title and the line with the match. `kind:ticket`, `kind:requirement`, `kind:adr` or `kind:design` at the start narrows the kinds. Up and Down choose, **Enter** opens the item, Esc closes.
- With no text, the palette lists the five most recently opened items of this browser.
- The **Search** entry in the rail opens the full results page (`#/search`), which has its own search box and **Kind** choice and lists up to 200 results.

## Ticket reader

One component shows a ticket, beside the board (split view) or full width at its item address. Other items (requirements, ADRs, design documents, commits) keep the read-only item page.

- Clicking a card or pressing Enter on it opens the reader on the right; the board stays visible and keeps its scroll position. Esc or the close button closes it. The selected card is highlighted. With several tickets opened in turn, the reader shows the latest one; there is no stack.
- Sections, top to bottom: title; a facts bar (status, priority, milestone, assignee, labels, blockers); description; acceptance criteria; Definition of Done; implementation plan; notes; final summary; relations with their graph; the ticket's file as written (collapsed).
- Text sections show rendered Markdown. Clicking one, or pressing Enter on it, turns it into a text box with the Markdown; leaving it saves it.
- Acceptance criteria and the Definition of Done are checklists: a box checks or unchecks at once, **Add** appends an item, and the **×** beside one removes it (CLI-011, CLI-015). Dependencies are edited in the facts bar.
- **Archive** or **Unarchive** and **Move up / Move down** are in the reader's menu, with **Renumber…** ([repository-check-ux.md](repository-check-ux.md)) and **Open full page**. **Open full page** goes to the item address, which shows the same reader at full width.
- Below 760px the reader covers the page and **Back** closes it.

## Saving

- A field saves when it loses focus, a checkbox when it changes, and a status choice when chosen. Priority is a choice (none, high, medium, low) saved when chosen. Each save sends the ticket's current version with only that field (WEB-004: the same file content as the equivalent CLI command).
- A small indicator by the field shows **Saving**, then **Saved**, or the server's reason when it refuses. A refused field keeps what was typed.
- When the file changed on disk since the reader loaded it, the save is refused (WEB-005) and the reader shows the current value of the field in a notice above the form, with **Use current** and **Keep mine**. **Keep mine** saves the typed value against the current version. A refused click on a checklist item offers no such choice, because the item's number may mean another one: the list shows the items as they are, marked "Changed on disk, not saved". Clicks may follow each other without waiting; one whose item has another number when its turn comes is refused the same way, marked "The list changed, not saved". A change on disk that touches no field being edited updates the reader in place.
- A field being edited is never replaced by a refresh; when the file changes on disk meanwhile, the reader keeps the typed text and the version it was based on, says so, and the save then shows both versions. There is no Save, Cancel or discard confirmation: leaving a field saves it, and Esc inside a field restores the saved value.
- **New ticket** opens the reader with the title, status and (with several systems) system fields and a **Create** button; the ticket exists once created. Its other fields become editable straight after, and nothing else needs an explicit save.

## Changes made elsewhere

- A refresh updates changed cards and rows in place. It keeps the scroll position of the page, of each column and of the reader, and the focused element.
- A ticket that changes on disk while open updates in the reader unless one of its fields is being edited, which keeps the typed text and shows the changed value as above.

## Settings

Settings keeps its content (WEB-009) and its per-section **Save** and **Revert**. A list of its sections along the left edge jumps to each one.

## Out of scope

Editing requirements, ADRs and design documents; a list or table view of tickets; keyboard shortcuts other than the palette, the reader's close and the field keys above.
