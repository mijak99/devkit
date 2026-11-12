# Ticket files
Specs: STORE-001, STORE-002, STORE-003, STORE-004

How core reads and writes Backlog.md ticket, draft and milestone files without disturbing bytes it does not change.

## Model

A `TicketDoc` is an optional frontmatter block plus a body. Rendering concatenates their texts, so a file that is parsed and rendered without edits comes back unchanged by construction.

- **Frontmatter** is a list of top-level entries, each holding its original text: the key line, its value lines, and any blank or comment lines that follow. A top-level key is a line starting at column 0 with an identifier and a colon. Text before the first key is kept as an entry without a key.
- **Body** is kept as text. Sections and checklists are located on demand, never stored separately.

## Reading

Values are parsed one entry at a time with a YAML parser, so a malformed entry fails alone. Unquoted `@handle` values under `assignee` and `reporter` are quoted before parsing, matching what Backlog.md accepts.

Body content is found by marker comments (`<!-- SECTION:NOTES:BEGIN -->` … `END`, `<!-- AC:BEGIN -->`, `<!-- DOD:BEGIN -->`). Where markers are absent or unterminated, as in older Backlog.md tickets, the `## Heading` and the next level-2 heading bound the content. Headings inside fenced code or marker blocks are content, not section boundaries.

## Writing

- **Changing a key** rewrites that entry's text and keeps its trailing blank and comment lines. Values are rendered as Backlog.md renders them: plain scalars where they read back unchanged, otherwise single-quoted; lists as `  - item`, an empty list as `[]`.
- **Adding a key** places it after the nearest key that precedes it in Backlog.md's key order; keys Backlog.md does not know go last.
- **Changing a section** rewrites only the text between its markers, or between its heading and the next heading for marker-less sections, which stay marker-less.
- **Appending to a section** inserts a blank line and the new text after its last non-blank line; the existing text is not rewritten.
- **Adding a section or checklist** inserts it with markers where Backlog.md would place it: plan after the checklists, notes before comments and the final summary, the final summary last.
- **Checking an item** rewrites its one checkbox character. A new item is numbered one above the highest.
- Line endings follow the file's: CRLF files get CRLF in inserted text.

Long values are not folded at 80 columns the way Backlog.md folds them; both forms read back the same.

## Where to look

- `crates/devkit-core/src/frontmatter.rs`, `body.rs`, `ticket.rs`
- `crates/devkit-core/tests/golden.rs` and `tests/fixtures/backlog-md` (Backlog.md's own tickets)
