# Checking a repository: UX
Specs: CHECK-001, TRACE-003, IDS-003, IDS-005, WEB-021, WEB-022, TUI-017

What a person sees and does to find and repair problems in a repository's contents: the findings of `check`, the matrix, and giving an item another number. In the web UI and the terminal UI. The rules are in [check.md](check.md), renumbering in [ids.md](ids.md).

## Findings

**Web**: **Check** in the rail, after **Search**, opens `#/check`. Its count of errors shows beside the name once the page has been opened. **Terminal**: view `4`.

```
 Check    [x] Errors  [x] Warnings     Commits since [ v0.3.0 ]       2 errors, 5 warnings

 docs/specs/auth.md
   error    12  CHECK-003  two requirements are AUTH-004                     Renumber…
   warning  31  CHECK-007  AUTH-009 has no test naming it
 backlog/tasks/task-7 - Login.md
   error     1  CHECK-002  blocked by TASK-99, which does not exist
```

- Findings are grouped by file, in the order `check` prints them, for the systems of the system filter.
- Choosing a finding opens its item (the requirement at that line, the ticket, the ADR, the commit). A file that holds no item, such as `devkit.toml`, is shown as text only.
- **Commits since** takes a tag or revision and adds the findings about commits, as `--since`. It is empty at first and kept per browser. An unknown revision shows git's reason beside the field. In the terminal `s` asks for it.
- **Errors** and **Warnings** hide the other kind; in the terminal `e` switches between all and errors.
- Without findings the page says `No findings` and which commits were checked, if any.
- `check` never changes a file, and neither does this page.

## Matrix

**Web**: a **Matrix** tab on the same page, `#/check/matrix/<from>/<to>`. **Terminal**: `o` in view `4` switches between the findings and the matrix.

```
 Matrix   From [requirement ▾]  To [test ▾]   [ ] Only gaps  [ ] Future requirements

 3 of 41 requirement items reach no test item.

 AUTH-001 Lock accounts      tests/auth.rs     verified by
 AUTH-002 Unlock             none
```

- It opens on requirement to test. Every row and every item reached links to its item; a gap reads `none` in the error colour.
- **Only gaps** leaves the rows that reach nothing. In the terminal `f` and `t` choose the kinds, `g` shows only gaps and `u` includes future requirements; each item reached has a row of its own below its source.

## Renumbering

- **Renumber…** is in the ticket reader's menu, on a requirement's and an ADR's page, and beside a finding about two items with one ID. In the terminal it is `I` on the board, on an open item and on such a finding.
- It opens a dialog that states what will change before anything is written:

```
 Renumber TASK-7 "Login" to TASK-113
 File     backlog/tasks/task-7 - Login.md  ->  task-113 - Login.md
 Updated  docs/specs/auth.md, backlog/tasks/task-9 - Logout.md
 Left unchanged, because another item is TASK-7 too:
   [ ] backlog/tasks/task-12 - Reset.md   line 9
   [ ] docs/design/login.md               lines 4, 30
 Tick a file to change its references as well.
                                                  [Cancel]  [Renumber]
```

- Only an ID that two items share has the last list. Nothing is ticked at first.
- **Renumber** writes the change as one operation, commits it when `auto_commit` is on, and opens the item under its new ID. The message says what was committed.
- When a file changed after the dialog opened, nothing is written; the dialog shows the plan as it is, and its reason.
- References left unchanged are listed again once it is done.
- In the terminal `j` `k` choose a file, Space ticks it, Enter renumbers and Esc cancels. The item's title is the first line under the dialog's, so that the new number is in view however long the title is.

## Waiting

| State | What shows |
|---|---|
| loading | the page's heading and choices at once, `Checking…` in the list |
| refreshing | the findings stay, with `updating` beside the count; an open dialog is not replaced |
| renumbering | the button reads `Renumbering…` and cannot be pressed twice |

The findings wait for one request, the matrix for another; neither waits for the other.
