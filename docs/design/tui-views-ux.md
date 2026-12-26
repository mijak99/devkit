# Terminal UI views: UX
Specs: TUI-001, TUI-015, TUI-016, TUI-017, TUI-018, WEB-011, WEB-012, REL-006, REL-011, REL-015, REL-019, REL-020

What a person sees and presses in the terminal UI's planning and releases views, and how to get from one view to another. The board, the ticket view, editing and search are in [tui-ux.md](tui-ux.md); the check and matrix view in [repository-check-ux.md](repository-check-ux.md); settings in [tui-settings-ux.md](tui-settings-ux.md). The web's planning and releases are in [planning-ux.md](planning-ux.md).

## Going between views

```
 devkit  1 Board  2 Planning  3 Releases  4 Check  5 Settings   [system: app]
```

- The top line names the five views, the shown one in bold. `1` to `5` open them from anywhere but a prompt or a list, so every view is one key away.
- `Tab` changes the system in every view. The words, filters and `v` of the board also narrow the cards in Planning.
- `Esc` closes what is open in a view (a ticket, a release page), then goes to the board. `?` lists the keys of the shown view.

## Planning

```
 devkit  1 Board  2 Planning  3 Releases  4 Check  5 Settings     by milestone
 ┌ No milestone (3) ┐ ┌ m-1 MVP (8) ──────┐ ┌ m-2 Later (2) ────┐
 │                  │ │ 5 of 8 done       │ │ All done: C close │
 │▶APP-14           │ │ APP-3 ! Review    │ │ APP-9 Done        │
 │ Add login        │ │ Lock accounts     │ │ Import            │
 └──────────────────┘ └───────────────────┘ └───────────────────┘
 ? help  h/l column  j/k card  H/L move  o by release  c new milestone  C close  U promote
```

- The columns are the web's: **No milestone**, the active milestones in ID order, then values that name none. `o` switches to releases: **No release**, the planned releases from the lowest version, then unknown values. A column's second line is its progress, whatever the filters show.
- Cards are the board's with the status after the ID, ordered by status, then as on the board. Enter opens a ticket and every editing key works on the selected card.
- `H` and `L` put the ticket in the previous or next column. `K` and `J` do nothing: order within a milestone is not stored.

| Key | By milestone | By release |
|---|---|---|
| `c` | asks for a title, creates the milestone | asks for a version (the suggested one filled in), then a goal that may be empty; plans the release |
| `C` | closes the column's milestone after a yes/no question | |
| `U` | asks for a version (the suggested one filled in), plans that release from the milestone and shows the release columns | |
| `e` | asks for the milestone's title | opens the release's page in Releases |

- A refusal (an unfinished ticket, a version that is taken) shows core's reason and changes nothing.

## Releases

```
 ┌ Releases ────────────────────────────────────┐
 │▶Unreleased        suggested 0.4.0            │
 │ 0.5.0  (planned)  Faster search     2 of 6   │
 │ 0.3.0  v0.3.0                                │
 │ 0.2.0  v0.2.0                                │
 │ 2026-q4  (composite)                         │
 └──────────────────────────────────────────────┘
 ? help  j/k choose  Enter open  c plan a release  M make a release
```

- Enter opens a page that scrolls like a ticket, with what the web's page shows: the range, the saved notes, the shipped tickets by label, partly included tickets and commits without a ticket; for a planned release its goal, draft notes and review; for a composite release its lines with their tags.
- On a planned release's page `t` edits the goal, `V` the version and `E` the draft notes in the editor.
- `M` makes a release from **Unreleased** or a planned one:
  1. Unreleased asks for the version, with the suggested one filled in. A planned release has its version.
  2. The notes open in the editor: the draft notes, or the generated ones when there are none. An empty file stops here. Notes that were written but not used come back the next time.
  3. A question states what happens: the tag and its commit, the tickets that lose their release, the shipped ones that get it, uncommitted changes if there are any, and that nothing is pushed. It opens on **No**, and PgDn scrolls a question that is longer than the screen.
- After a release is made, its page opens under a notice with the tag and `git push <remote> <tag>`, which stays until the page is closed.

## Waiting

| State | What shows |
|---|---|
| loading | the view's frame and top line at once, `reading…` in the body until git has answered |
| refreshing | the content stays; it is replaced when the files changed, with the selection on the same item; Releases says `reading…` in the frame's title |
| making a release | `tagging…` on the last line |
| no `tag` pattern | Releases shows core's reason, and the composite releases below it |
| nothing there | `no milestones: c creates one`, `no releases` |

Planning waits only for the files already read. Releases waits for the system's tags; a release's page also for its commits.
