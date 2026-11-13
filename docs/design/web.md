# Web server
Specs: WEB-001, WEB-002, WEB-003, WEB-004, WEB-005, WEB-006, WEB-007, WEB-008

How `devkit serve` serves the board, search and item pages, and writes through the core. What the user sees: [web-ux.md](web-ux.md). The choice of stack: [ADR 0015](../adr/0015-web-stack.md).

## Shape

`devkit-web` runs a small blocking HTTP server on 127.0.0.1 with one thread per request. The page, its script and stylesheet are compiled into the binary; there is no build step outside `cargo build`. The browser holds no file logic: it reads JSON, sends edits as JSON, and renders what the server returns.

## Ticket operations live in core

Creating and editing a ticket are core operations (`tickets::create`, `tickets::edit`) taking the same fields the CLI flags carry, and returning a file change for `Workspace::write`. The CLI and the server both call them, so the same edit yields the same bytes (WEB-004, [ADR 0008](../adr/0008-web-writes-through-core.md)).

Board order lives in each ticket's `ordinal`, as in Backlog.md ([ADR 0016](../adr/0016-board-order-in-ticket-ordinals.md)). A column lists tickets with an ordinal first, by ordinal, then the rest by priority and ID.

- **To another column**, a move is a status edit. `tickets::edit` removes the ordinal whenever the status changes, so the ticket takes its natural place and one file is written; the CLI's `task edit -s` does the same.
- **Within a column**, `tickets::place` gives the moved ticket an ordinal, and also each ticket above it that has none, since an unordered ticket sorts below every ordered one. The moved ticket takes the room between its neighbours, evenly spaced; when there is none, the window widens by one ticket each way until the tickets around it leave room, and only that window is respaced. The files are written in one `write_all` batch.
- An edit that only sets the ordinal leaves `updated_date` alone: placing a ticket is not editing it.

## API

| Method and path | Does |
|---|---|
| `GET /api/board?system=&completed=&archived=&<filters>` | the systems, the board's statuses, and its tickets with their system and card fields: active ones, plus completed and archived ones when asked |
| `GET /api/search?q=&kind=&systems=&<filters>` | search results (see below), at most 200, and the total |
| `GET /api/facets?systems=` | the values each ticket filter offers |
| `GET /api/items/<system>/<kind>/<id>` | one item: its fields, its content and its relations |
| `GET /api/tickets/<system>/<id>` | one ticket: every editable field and its version |
| `POST /api/tickets/<system>` | create; returns the ticket |
| `PUT /api/tickets/<system>/<id>` | edit; body is the changed fields and the version they were based on |
| `POST /api/tickets/<system>/<id>/move` | status and position (`after`, `before` ticket IDs) |
| `POST /api/tickets/<system>/<id>/archive`, `/unarchive` | move the file to or from `backlog/archive/tasks` (CLI-007) |
| `GET /api/changes?since=` | waits up to 25 s for the repository to change, then returns its new stamp |

`<filters>` are `status`, `label`, `milestone`, `assignee` and `priority`; a ticket passes when it matches every one given, ignoring case. `systems` is a comma-separated list, all systems when absent. In an item path, an ID holding `/` (a design document or test) is one percent-encoded segment, and `-` stands for the empty system of a commit touching several systems.

A version is a hash of the file's content as read. An edit based on another version is refused with 409 and the current ticket (WEB-005). A move is applied to the tickets as they are on disk when it arrives. Errors return 4xx with the core's message.

## Changes on disk

The server keeps a stamp of the repository: a hash over every source file's path, modification time and size, the same listing the index uses. `GET /api/changes` compares it every few hundred milliseconds and returns when it differs, and the page then refetches what it shows. Every request opens the workspace through the index, so reads always reflect the files.

## Search

Search scans the items of the selected systems: tickets in every location, requirements, ADRs and design documents, or one kind when `kind` is given, and only tickets when a filter is set. An item matches when every word of `q`, lowercased, occurs in its ID and title or its text. Results sort by whether the title holds every word, then by kind in that order, then by ID number, ID and system; each carries the first line of its text holding a word, cut to 160 characters around it. An empty `q` with a filter lists the matching tickets without reading their files.

There is no text index: each query reads the files it searches, each once. That is fast enough at this repository's size; text can move into the index when it is not.

## Item content and relations

An item's content is its text as written: a ticket's, ADR's, design document's or test's whole file, a requirement's lines from its heading to the next heading of the same or a higher level, a commit's message from `git show`. Relations come from `Workspace::links` after `add_history`, so commits and the `changes` relations they give tickets appear as in `trace`; each end is the related item's system, kind, ID and title, or the reference as written when it names no item.

## Safety

The server listens on 127.0.0.1 only. Requests whose `Host` is not `127.0.0.1:<port>` or `localhost:<port>` are refused (DNS rebinding), writes must be JSON (`Content-Type: application/json`, so a cross-site form cannot send them), and a write carrying an `Origin` that is not the server's own is refused.

## Where to look

- `crates/devkit-web/src/` (server, routes, embedded `ui/`); `crates/devkit-core/src/tickets.rs`
- `crates/devkit-web/tests/`
