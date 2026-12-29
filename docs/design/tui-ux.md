# Terminal UI: UX
Specs: TUI-001, TUI-002, TUI-003, TUI-004, TUI-005, TUI-006, TUI-007, TUI-008, TUI-009, TUI-010, TUI-011, TUI-012, TUI-013, TUI-014, TUI-020

What a person sees and presses on the board of `devkit tui`. Its other views, opened with `1` to `5`: [tui-views-ux.md](tui-views-ux.md). How it is built: [tui.md](tui.md). The browser's board is [web-ux.md](web-ux.md).

## Layout

```
 devkit  1 Board  2 Planning  …   [system: devkit]  /lock  label:fix
 ┌ To Do (4) ───────┐ ┌ In Progress (1) ─┐ ┌ Review (0) ─────┐ ┌ Done (31) ──┐
 │ APP-12 !        │ │ APP-50          │ │                 │ │ APP-3      │
 │ Lock accounts    │ │ Terminal UI      │ │                 │ │ Ticket CLI  │
 │ fix · 2/5        │ │ feat · 0/7       │ │                 │ │ ...         │
 │▶APP-14          │ │                  │ │                 │ │             │
 └──────────────────┘ └──────────────────┘ └─────────────────┘ └─────────────┘
 ? help  h/l column  j/k card  Enter open  H/L move  K/J reorder  / search  F find all  …
```

- The top line names the views, the shown one in bold, the system (with several), and the words and filters in force. When they do not fit, the views that are not shown keep only their digits.
- Columns are as wide as the terminal allows, equal width, at least 24 characters. When they do not fit, the board scrolls sideways to keep the selected column in view, and stands still while the selection moves between columns that are shown (TUI-020).
- A card is three lines: ID with a priority mark (`!` high, `·` medium, blank low or none), the title cut to the width, then labels, the assignee and acceptance progress `2/5`. The selected card is marked `▶` and in reverse video.
- The last line holds the keys that apply in the current mode, and messages: a message shows there for a few seconds, and an error stays until the next key. A message longer than the line takes more lines, at most half the screen, and the web address is not shown meanwhile.
- With `tui --serve` the web board's address is at the right end of the last line (`http://127.0.0.1:7777/`), dim like the keys, whatever the mode; on a terminal narrower than the address it is left out.
- `v` adds the completed and archived tickets to their status columns, their titles dimmed and `completed` or `archived` after the ID; the top line then reads `+completed +archived`. Archiving asks nothing: `A` on the archived ticket brings it back, to the active tickets also when it was completed. The message says that `v` on the board shows it.
- Every status column is shown, the last as the others. A long column, like every list, stands still while the selection moves within what is shown, and scrolls by just enough when it goes past the top or bottom (TUI-020).
- Each column remembers its selected card and stays scrolled to it: `h` and `l` go to the card last selected there, the first one the first time. When that card has left the column, the one that took its place is selected. Planning's columns do the same.

## Keys

| Mode | Key | Does |
|---|---|---|
| board | `h` `l` or ← → | previous, next column |
| board | `j` `k` or ↓ ↑ | next, previous card |
| board | `g` `G` or Home End | first, last card of the column |
| board | PgDn PgUp | a screen of cards down, up in the column |
| board | `Enter` | open the ticket |
| board | `H` `L` | move the ticket to the previous, next column |
| board | `K` `J` | move the ticket up, down in its column |
| board | `n` | new ticket |
| board | `/` | type search words |
| board | `f` | set a filter |
| board | `Esc` | clear words and filters |
| board | `v` | show or hide completed and archived tickets |
| board | `Tab` | next system (several systems) |
| board | `?` | key list |
| board | `q` or Ctrl+C | quit |
| ticket | `j` `k` or ↓ ↑, PgDn PgUp, Home End | scroll by a line, by a screen, to the start or end |
| ticket | `t` `s` `p` `#` `a` `m` | edit title, status, priority, labels, assignees, milestone |
| ticket | `b` `R` | edit what blocks it (IDs), choose its planned release |
| ticket | `E` `P` `N` `S` | edit the description, plan, notes, final summary in the editor |
| ticket | `x` | tick or untick acceptance criteria and Definition of Done items |
| ticket | `+` `D` `-` | add an acceptance criterion, add a Definition of Done item, choose one of either to remove |
| ticket | `A` | archive the ticket, or bring an archived one back |
| ticket | `I` | give the ticket another number |
| any | `F` | find in tickets, requirements, ADRs and design documents |
| ticket | `r` | switch between the ticket and its relationships |
| ticket | `Esc` or `q` | back to the board |

All of these but scrolling, `r` and `Esc` also work on the board, on the selected card; labels use `#` because `l` moves right. Arrows are accepted wherever a letter moves. PgDn, PgUp, Home and End work in every view and list; in a dialog with text above its options they scroll the text, so that reading a question never changes its answer.

## Ticket view

The fields come first, then each section under its bold heading. The description, plan, notes and final summary are rendered:

| Markdown | Shows as |
|---|---|
| heading | bold and underlined, without the `#` |
| bold, italic, struck | the terminal's bold, italic and strikethrough |
| list | `•` or the number, wrapped lines under the text; a task has `[x]` or `[ ]` |
| table | columns separated by `│`, a rule under the header, long cells wrapped |
| code | in its own colour; a block indented two cells. Without colour, inline code keeps its backticks |
| quote | `│` at the left |
| link, image | the text underlined, then the address dim in brackets when it differs |
| HTML | as written; comments are hidden |

Line breaks are kept as written. Acceptance criteria and Definition of Done show their items' text as written.

## Moving

`L` moves the selected ticket to the next column and `H` to the previous: its status changes, it takes its natural place there (priority, then ID) and the selection goes with it. `K` and `J` place it above or below its neighbour. With words or filters set, the neighbour is the card shown above or below. Pressing a move that cannot happen (first card up, last column right) does nothing and says nothing.

## Editing and creating

- A one-line prompt shows the field name and the current value, editable with the usual keys: characters, Backspace, ← →, Home, End. Enter saves, Esc discards. Lists (labels, assignees, the IDs a ticket is blocked by, `system:ID` for another system's) are comma-separated; an empty value clears.
- **Status**, **priority** and **release** show the allowed values as a list: ↑ ↓ and Enter choose, Esc discards. Status lists the configured statuses; priority lists high, medium, low and none; release lists the planned releases that are not made, highest version first, then none. A release the ticket has that is made or not planned stands first.
- `x` lists the acceptance criteria, then the Definition of Done, each as `[x] AC #1 text` or `[ ] DoD #1 text`. Enter ticks or unticks the chosen one and saves it at once; the list, titled with the ticket's ID, stays open for the next until Esc.
- `+` asks for the text of a new acceptance criterion and `D` for that of a Definition of Done item; an empty one is refused with "the item is empty". `-` shows the list `x` shows, and Enter removes the chosen item. Without any items `x` and `-` say "no acceptance criteria or Definition of Done".
- `n` asks for a title and creates the ticket in the default status, whichever column is selected, with the Definition of Done items `task create` adds, then selects it.
- `E` hands the terminal to the editor on the description, `P` on the plan, `N` on the notes and `S` on the final summary; closing it saves. Unchanged text saves nothing.
- A refused value shows the core's message ("unknown status `Bogus`; statuses: …") and writes nothing.

## Search and filter

- `/` opens a search line on the last line of the screen, so the board stays in view. Typing narrows the board as the person types; Enter keeps the words and returns to the board, Esc discards the line.
- `f` asks which filter (label, assignee, milestone, priority, release) and then offers the values the shown system's tickets use, with Any first and releases from the highest version down. Values match ignoring case. Filters and words combine; a ticket is shown only when it matches all.
- `F` asks for words and lists every ticket, requirement, ADR and design document of the shown system that holds them, on the whole screen, two lines each: ID, title and kind (with `completed` or `archived`), then the line that matched. The item named by its ID comes first. `j` `k` choose, Enter opens: a ticket in the ticket view, anything else, and a ticket that shares its ID with another, as rendered text to read. Esc goes back to the list, then to the board, which is as it was. `F` again starts from the same words. No match says "nothing found".
- The top line shows what is in force, for example `/lock  label:fix`. `Esc` on the board clears all. Column counts show the tickets shown.
- When nothing matches, the columns are empty and the middle of the board says "no ticket matches".
- The selection stays on its ticket while it is shown; when it is not, it stays at the same place in its column, or on the last card there.

## Relationships

`r` in the ticket view swaps its text for a picture of the ticket's relations, and `r` again swaps back. The title of the frame then reads `APP-2 · relationships`. It only shows: `j` `k` scroll it, the editing keys still act on the ticket, and nothing in it is selectable.

```
┌ APP-2 · relationships ──────────────────────────────────────────────────────────┐
│                                    ┏━━━━━━━━━━━━━━━━━━━━━━┓                      │
│     APP-1 Parser [Done] ─blocks─▶ ┃ APP-2               ┃ ─relates─▶ APP-3 We…│
│                                    ┃ Web board            ┃ ─relates─▶ APP-99 (…│
│                                    ┃ [In Progress]        ┃                      │
│                                    ┗━━━━━━━━━━━━━━━━━━━━━━┛                      │
└──────────────────────────────────────────────────────────────────────────────────┘
```

- Items that come before the ticket or point at it are on the left, right-aligned against their arrows, those after it or that it points at on the right, as on the item page: `implements`, `verifies`, `covers`, `cites` and `supersedes` are drawn from the earlier artifact with the reverse name (`implemented by`). An item related both ways appears on both sides.
- A label is the ID (`system:ID` across systems), the title cut to 40 characters and, for a ticket, `[status]`. A ticket in its system's last status is green, and so is the ticket's own box when it is done; a reference that names no item reads `ref (not found)` in red; arrows and their names are dim.
- At most 25 related items are drawn; `N more not drawn` follows.
- When either side would get less than 16 characters for labels, the relations are listed instead, `← blocks  APP-1 Parser [Done]` for those before the ticket and `→ implemented by  a1b2c3d …` for those after it.
- A ticket without relations shows "This item has no relations."

## Colour

Colour uses the terminal's named colours, so a theme changes it, and every meaning also has a mark, bold or reverse video, so nothing depends on colour alone (TUI-008).

| What | Colour |
|---|---|
| Column heading and border | first status blue, last status green, those between yellow, an unlisted status red; the selected column bold |
| Priority mark | `!` red and bold, `·` yellow |
| Card ID | cyan; the rest of a card in the terminal's own colour, the labels and assignees dim |
| Acceptance progress | green when every criterion is checked, else dim |
| Selected card | reverse video, without other colours |
| Top line | system cyan, search words and filters yellow |
| Messages | errors red and bold, confirmations green; the key list dim |
| Ticket view | the ticket's ID and title bold, section headings bold cyan, field names dim, a checked item green, code magenta, link addresses dim |
| Prompts and lists | border cyan, the chosen entry bold with `▶` |

`NO_COLOR` set to anything but the empty string turns every colour off; bold and reverse video stay.

## Commits

With `auto_commit: true` in the system's `backlog/config.yml`, each write is committed at once and the message line ends with `(committed)`: `APP-1: In Progress (committed)`. When git refuses, the line reads `APP-1: In Progress; written but not committed: <git's reason>` in red until the next key, and the board shows the file as written. With `auto_commit` off the message line says only what was done.

## Changes made elsewhere

Edits from the CLI, an editor, `git pull` or the web board appear within about a second, keeping the selection on the same ticket. A message says "reloaded" only when the shown tickets changed. A write that meets a changed file is refused with "the ticket changed on disk" and the board reloads. A text edited in the editor whose save is refused stays in a temporary file whose path is shown.

## Small terminals and no terminal

Below 40 columns by 10 rows the board shows "terminal too small" and keys still work. Without a terminal on input or output the command prints why to stderr and exits 1.
