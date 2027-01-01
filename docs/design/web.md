# Web server
Specs: WEB-018, WEB-001, WEB-002, WEB-003, WEB-004, WEB-005, WEB-006, WEB-007, WEB-008, WEB-009, WEB-010, WEB-011, WEB-012, WEB-013, WEB-014, WEB-021, WEB-022

How `devkit serve` serves the board, planning, releases, search, item pages and settings, and writes through the core. What the user sees: [web-ux.md](web-ux.md), [planning-ux.md](planning-ux.md) and [repository-check-ux.md](repository-check-ux.md). The choice of stack: [ADR 0015](../adr/0015-web-stack.md).

## Shape

`devkit-web` runs a small blocking HTTP server on 127.0.0.1 with one thread per request. The page, its script and stylesheet are compiled into the binary; there is no build step outside `cargo build`. The browser holds no file logic: it reads JSON, sends edits as JSON, and renders what the server returns.

## Ticket operations live in core

Creating and editing a ticket are core operations (`tickets::create`, `tickets::edit`) taking the same fields the CLI flags carry, and returning a file change for `Workspace::write`. The CLI and the server both call them, so the same edit yields the same bytes (WEB-004, [ADR 0033](../adr/0033-every-operation-in-core-and-offered-by-every-ui.md)). The server writes every ticket change with `tickets::save`, which also commits it as the settings direct ([ADR 0023](../adr/0023-behaviour-belongs-to-the-engine.md), WEB-018): the JSON of create, update, move, archive and unarchive carries `committed` (the subject) when a commit was made and `warning` when git refused it, which the page shows as a message.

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
| `GET /api/items/<system>/<kind>/<id>` | one item: its fields, its content, its content as HTML for a Markdown item, and its relations; `?file=&line=` picks one of several sharing the ID, and an item in relations, findings, the matrix, search results and releases carries that `file` and `line` when its ID is shared |
| `GET /api/tickets/<system>/<id>` | one ticket: every editable field, its version, and its text sections rendered as HTML (`html`, as ADR 0018 renders item pages) |
| `POST /api/tickets/<system>` | create; returns the ticket |
| `PUT /api/tickets/<system>/<id>` | edit; body is the changed fields and the version they were based on |
| `POST /api/tickets/<system>/<id>/move` | status and position (`after`, `before` ticket IDs) |
| `POST /api/tickets/<system>/<id>/archive`, `/unarchive` | move the file to or from `backlog/archive/tasks` (CLI-007) |
| `GET /api/planning?system=&by=&completed=&archived=&<filters>` | the milestone columns of a system, or with `by=release` its release columns (see below), each with its progress and cards |
| `GET /api/release/<system>` | the system's released versions, newest first, its `planned` releases and its `composites` (`releases::composites`) and the `next_version` to plan (`plans::next_version`, also in `/api/planning`); `error` when it has no tag pattern |
| `POST /api/release/<system>` | `{version, notes}`: tag HEAD as `releases::create` does; 201 with the tag, commit and warnings, 422 with the reason when refused |
| `POST /api/plans/<system>` | `{version, title?, notes?}`: plan a release (`plans::edit`), 201; 422 when refused |
| `PUT /api/plans/<system>/<version>` | `{title?, notes?, rename?}`: change a plan (`""` clears the title); 409 when the file changed |
| `POST /api/milestones/<system>/<id>/promote` | `{version}`: `plans::promote`, 201; 422 when refused |
| `POST /api/milestones/<system>` | `{title}`: add an active milestone (`settings::add_milestone`), 422 when refused |
| `POST /api/milestones/<system>/<id>/close` | archive the milestone (`settings::close_milestone`), 422 while an unfinished ticket names it |
| `GET /api/release/<system>/<version>` | the release: range, commits, notes groups, partly included tickets and the saved message; `-` as the version gives the unreleased changes, with the suggested version |
| `GET /api/check?systems=&since=` | the findings of `check::check` in those systems, each with its `item` and whether it can `renumber`, their counts, and `since_error` when git does not know the revision |
| `GET /api/matrix?systems=&from=&to=&future=` | the rows of `devkit_index::matrix` whose source is in those systems, each with the items reached and the path there |
| `POST /api/renumber/plan` | `{path, id, line?, rewrite?}`: what `renumber::offer` gives for that item, with a version; writes nothing |
| `POST /api/renumber` | the same with the `version` shown: `renumber::apply`; 409 with the `current` plan when it is another one |
| `GET /api/changes?since=` | waits up to 25 s for the repository to change, then returns its new stamp |

`<filters>` are `status`, `label`, `milestone`, `assignee`, `priority` and `release`; a ticket passes when it matches every one given, ignoring case. `systems` is a comma-separated list, all systems when absent. In an item path, an ID holding `/` (a design document or test) is one percent-encoded segment, and `-` stands for the empty system of a commit touching several systems.

A version is a hash of the file's content as read. An edit based on another version is refused with 409 and the current ticket (WEB-005). A move is applied to the tickets as they are on disk when it arrives. Errors return 4xx with the core's message.

## Configuration

Settings are edited by core operations in `settings.rs`, each taking a section's new value, validating it, writing it and committing it as a ticket change is ([ADR 0033](../adr/0033-every-operation-in-core-and-offered-by-every-ui.md), WEB-018). The server compares the version the page was shown with the file's current one first; the write refuses a file changed in between. Nothing is written unless every check passes.

- **`backlog/config.yml`**: statuses, default status and labels. Only the changed keys' lines are rewritten, in Backlog.md's style (`statuses: ["To Do", "Done"]`); a missing key is appended. Other keys, their order and anything devkit does not read stay as they are. Names are trimmed, non-empty and unique ignoring case, and the default status is one of the statuses.
- **Milestones**: files in `backlog/milestones`, as Backlog.md keeps them. Adding one writes `m-<n> - <title in lower case>.md`, `n` one above the highest of the system's active and archived milestones (`m-0` for the first), with a `title:` and a `## Description`. Renaming rewrites the frontmatter's `title:` line and keeps the file name. Archiving moves the file to `backlog/archive/milestones`; closing one from planning is the same edit.
- **`devkit.toml`**: systems (path, tag, tests) and `[[relation]]` entries, edited with `toml_edit` so comments, order and the `[check]` table stay as they are. The result must pass `Config::parse`, and a tag pattern must hold `{version}`. Existing system tables are edited in place, writing only the keys whose value changes; `[[relation]]` holds the types that differ from the built-in ones, and is rewritten only when that set changes.
- **What files mean**: the edited configuration is checked against the workspace. Removing a status or label that was configured and that an active or completed ticket uses is refused with the tickets' IDs, as is renaming a milestone such a ticket names by ID or title, or archiving one that an unfinished ticket names (a ticket with its system's last configured status does not hold an archive). Archived tickets do not count. For `devkit.toml`, the workspace is assembled again from the new configuration (`Workspace::sources` and `parse` take a `Config`): every item other than a test file must keep its system, and every relation outside test files must still be read, under the same type, from the same line. Test files come and go with their patterns.

| Method and path | Does |
|---|---|
| `GET /api/config?system=` | that system's (the first one's, when it names none) statuses, default, labels and active milestones, the systems, the relation types and the built-in ones, and a version for each of `config.yml`, the milestones and `devkit.toml` |
| `PUT /api/config/<system>/backlog` | statuses, default status and labels |
| `PUT /api/config/<system>/milestones` | the milestone list: titles by ID, new ones without an ID, archived ones left out |
| `PUT /api/config/devkit` | systems and configured relation types |

Each `PUT` body carries the version it was based on and returns what `GET /api/config` returns for its `?system=`. A stale version is refused with 409, a refused change with 422 and the core's message.

## Changes on disk

The server keeps a stamp of the repository: a hash over `devkit.toml`, each system's `backlog/config.yml` and release files (`backlog/releases/`, `releases/`), and every source file's path, modification time and size, the same listing the index uses. `GET /api/changes` compares it every few hundred milliseconds and returns when it differs, and the page then refetches what it shows. Every request opens the workspace through the index, so reads always reflect the files. The one cost that grows with the repository and not with the tickets is the directory walk behind a `tests` pattern with `**`, which visits every folder below its base (except `.git`, `.devkit`, `node_modules` and `target`) on each request and each poll. The server therefore remembers each walk for three seconds (`workspace::remember_walks`, set when the server binds). The files found are still stat'ed on every read, so a ticket change shows at once, and only a test file added or removed shows up to three seconds late.

## Planning

`/api/planning` puts the system's tickets into columns: one keyed `""` for tickets without a milestone, one per active milestone in ID order keyed by its ID, then one per remaining milestone value as written. A ticket's `milestone` selects the column whose key it equals, or the active milestone whose title it equals, ignoring case. `done` and `total` count the column's active and completed tickets whatever the filters and toggles, `done` those with the last configured status; the cards are the shown tickets, ordered by status in configured order, then by board order.

Moving a card between columns is an ordinary ticket edit: the page reads the ticket's version and sends `PUT /api/tickets/<system>/<id>` with `milestone` set to the column's key, so the write is `task edit --milestone`'s. `?by=release` gives the release columns: `""` (no release), then the plans not made yet by version, lowest first (key and `id` the version, `title` the goal), then values naming neither a plan nor a made release; a made release's value gets no column unless `archived` is asked for, and `all_done` is false. `by` in the answer says which. `done` and `total` are followed by `all_done` (a milestone column with a ticket and `done == total`). A milestone value that names an archived milestone's ID or title gets no column unless `archived` is asked for. Adding and closing a milestone are the only planning writes of their own: `milestone_action` calls `settings::add_milestone` and `settings::close_milestone`, which build the file changes `PUT /api/config/<system>/milestones` would, and write them with the files they replace as the check, so a concurrent change gives 409.

## Releases

`/api/planning` returns the columns of `planning::columns`, which the terminal UI shows too. `/api/release` runs `releases::release` and lists what `Release::groups` gives, the same function `release notes` prints ([releases.md](releases.md)), with each ticket's status, the suggested version, the tag's saved message and, for the unreleased changes, the `generated` notes the create form starts from. `POST /api/release/<system>` calls `releases::create`, so its refusals are the CLI's, and its answer lists the tickets that lost their release and those that got it. `GET /api/release/<system>` also lists the `planned` releases (version, goal, progress); the release of a planned version is `{plan: ...}` with the review `plans::review` gives and the `generated` notes of the unreleased changes. `Workspace::change_stamp` includes the plan files, so the page refreshes when one changes. A commit's item page is found by its hash alone, since a release lists commits without their system.

## Search

`devkit_core::search` does the work for both this API and `devkit search` ([cli.md](cli.md#search)). Search scans the items of the selected systems: tickets in every location, requirements, ADRs and design documents, or one kind when `kind` is given, and only tickets when a filter is set. An item matches when every word of `q`, lowercased, occurs in its ID and title or its text; a word of letters then digits (`web006`) also matches with a dash between them (`web-006`), as an ID is written. Results sort by whether the query is the item's ID, then by whether the title holds every word, then by kind in that order, then by ID number, ID and system; each carries the first line of its text holding a word, cut to 160 characters around it. An empty `q` with a filter lists the matching tickets without reading their files.

There is no text index. Core keeps the text of each file it has read for the life of the process, with the file's modification time and length, and a query or an item page reads again only the files where either differs. So `serve` and the terminal board read a file once until it changes, while each `devkit search` is its own process and reads every file it searches. The text stays out of the index because every command loads all of the index's rows when it opens the workspace ([index.md](index.md#opening-through-the-index)).

## Item content and relations

An item's content is its text as written: a ticket's, ADR's, design document's or test's whole file, a requirement's lines from its heading to the next heading of the same or a higher level, a commit's message from `git show`. Relations come from `Workspace::links` after `add_history`, so commits and the `changes` relations they give tickets appear as in `trace`; each end is the related item's system, kind, ID and title, or the reference as written when it names no item.

## Rendered content

A Markdown item's content (a `.md` file's item; not a test or commit) also comes as HTML, rendered on the server by `markdown.rs` with `pulldown-cmark` ([ADR 0018](../adr/0018-markdown-rendered-on-the-server.md)): CommonMark with tables, task lists and strikethrough, and the frontmatter as a YAML code block. The page inserts that HTML as it is, so the renderer is where the file's own markup is stopped (WEB-010):

- Raw HTML, block or inline, becomes text: a block as an `html` code block, inline HTML escaped in place. Blocks and inline pieces that are only HTML comments, such as Backlog.md's section markers, are dropped.
- A link or image keeps its tag only when its URL has no scheme or an `http`, `https` or `mailto` one; otherwise only its text is kept. A relative link whose path, taken from the item's directory, is another item's file leads to that item's page, its `#fragment` dropped; one to a file without an item, such as a spec, stays as written.
- In text outside code, links and images, each word holding a digit is resolved with `Workspace::resolve` from the item's system, so `TASK-3`, `WEB-008`, `0015` and `worker:TASK-1` link as the CLI would resolve them. Only a single match links; the item's own ID does not.

Every response also carries `Content-Security-Policy: script-src 'self'; object-src 'none'; base-uri 'none'`, so markup that got past the renderer still could not run script.

### Diagrams

A ```` ```mermaid ```` block reaches the page as `pulldown-cmark` renders any fenced block, `<pre><code class="language-mermaid">`. The page draws it in the browser with mermaid.js 11.17.2, vendored as `src/ui/mermaid.min.js` and served from `/mermaid.js` ([ADR 0019](../adr/0019-mermaid-diagrams-in-the-browser.md)) (WEB-013):

- `app.js` adds the script to the page the first time a page holds a diagram; other pages never load it.
- Each block is rendered twice, with mermaid's `default` and `dark` themes, `securityLevel: "strict"` and SVG text labels instead of HTML ones. The two SVGs become `data:` URLs in a `<picture>` whose dark source has `media="(prefers-color-scheme: dark)"`, replacing the `<pre>`. As an image, the SVG runs no script and fetches nothing, so the sanitizer is not the only guard. While measuring labels mermaid parses their text as HTML in the page; an event handler in it is stopped by the CSP and fetches nothing.
- A block mermaid cannot parse keeps its `<pre>`, with the error message in a `<p class="diagram-error">` after it.

### Relationship graph

`/api/items/...` also returns `graph`: `null` for an item without relations, else `{source, omitted}`, built by `graph.rs` from `star::star`, the model in core that the terminal board also draws (TUI-009), from the same links as `relations` (WEB-014, [ADR 0020](../adr/0020-relationship-graph-inline-svg.md)):

- `source` is a `flowchart LR`. `star::star` decides what it holds, and `graph.rs` only writes it as mermaid. Node `n0` is the item; each distinct related end, in the order of the relations, gets the next `nK`, up to 25. Each relation to a drawn end is an edge in its own direction, duplicates dropped: an outgoing one `n0 -->|"name"| nK`, an incoming one `nK -->|"name"| n0`, named by the relation type's name in both cases, so `TASK-1 blocks` the item reads left to right. A link is incoming when its other end is not its relation's `to`. The types in `LATER_FIRST` in `star.rs` (`implements`, `verifies`, `covers`, `cites`, `supersedes`) have the later artifact as their source, so their direction is reversed and the edge is named by the reverse name: a requirement is `implemented by` its commit, drawn from the requirement to the commit. `flowchart LR` ranks sources before targets, so incoming ends land left of the item and outgoing ones right; an end related both ways sits where the layout puts it. A node's label is `ID: title` (`system:ID` across systems), the title cut to 40 characters, or `ref (not found)` for a reference naming no item. A ticket's label has a second line, `[status]`, after a `<br>` the server writes itself; a `<br>` in file text is entity codes and stays text. A ticket whose status is its system's last configured one, as planning counts done, gets `class nK done`, and `classDef done` draws it with a green border.
- Every label and edge name is quoted, and every character in it other than an ASCII letter, digit or space is written as mermaid's entity code `#<code point>;`. File text therefore cannot close the quote, add a node or edge, start a markdown string or carry markup.
- A related item's node gets `click nK href "<url>"`, the URL being `#/item/<system>/<kind>/<id>` percent-encoded as in rendered content. The item's own node and a missing reference get none.
- `omitted` counts the related ends beyond 25.

The page renders `source` with the settings other diagrams use, in the `default` and `dark` themes, and inserts both SVGs into a `<div class="graph">` above the Relations list; CSS shows the light one or the dark one by `prefers-color-scheme`. Mermaid draws the labels' entity codes as written, so the page decodes them in the SVG's text nodes, setting text only. Mermaid breaks a word too long for its node anywhere, even inside a code, so an unfinished code at the end of one line is joined with the start of the next line of the same label before decoding. Beneath it, `omitted` reads "N more in Relations". The graph is drawn through the same queue as other diagrams, so mermaid's global settings never change mid-render.

## Safety

The server listens on 127.0.0.1 only. Requests whose `Host` is not `127.0.0.1:<port>` or `localhost:<port>` are refused (DNS rebinding), writes must be JSON (`Content-Type: application/json`, so a cross-site form cannot send them), and a write carrying an `Origin` that is not the server's own is refused.

## Where to look

- `crates/devkit-web/src/` (`lib.rs` server and routes; `request`, `board`, `find`, `pages`, `writes`, `check` and `config` handlers; embedded `ui/`, whose `js/*.js` files are served joined as `/app.js`); `crates/devkit-core/src/tickets.rs`, `crates/devkit-core/src/settings.rs`
- `crates/devkit-web/tests/`
