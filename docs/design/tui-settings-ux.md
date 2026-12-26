# Terminal UI settings: UX
Specs: TUI-018, WEB-009

What a person sees and presses in the settings view of the terminal UI, view `5` ([tui-views-ux.md](tui-views-ux.md)). It edits what the web's Settings page edits ([web-ux.md](web-ux.md)), with the same refusals.

```
 devkit  1 Board  2 Planning  3 Releases  4 Check  5 Settings     [system: app]
 ┌ Settings ─────────────────────────────────────────────────────┐
 │ Statuses                         backlog/config.yml            │
 │▶  To Do  (default)                                            │
 │   In Progress                                                 │
 │   Done                                                        │
 │ Labels                                                        │
 │   feat                                                        │
 │ Milestones                                                    │
 │   m-1  MVP                                                    │
 │ Systems                          devkit.toml                  │
 │   app   .   tag v{version}   tests **/tests/**                │
 │ Relation types                                                │
 │   blocks / blocked by   ticket -> ticket   built-in           │
 └───────────────────────────────────────────────────────────────┘
 ? help  j/k choose  Enter edit  c add  - remove  K/J order  d default
```

- One list holds every section under its heading, with the file it is saved in. `]` and `[` jump to the next and previous section.
- Each change is saved at once, as every edit in the terminal UI is. There is no Save key and nothing unsaved to lose.

| Key | Does |
|---|---|
| Enter | asks for the new text of a status, label or milestone title. For a system or relation type it first lists its fields (path, tag pattern, test patterns; name, reverse name, from, to) |
| `c` | adds to the section the cursor is in. A system asks for its name, then its path; a relation type for its name, then its reverse name |
| `-` | removes the row after a yes/no question. A milestone is archived, and an overridden built-in relation type goes back to the built-in one |
| `K` `J` | moves a status up or down in board order |
| `d` | makes the status the default for new tickets |

- A refused change keeps the typed text in the prompt and shows core's reason: the tickets still using a status, label or milestone, or the two systems sharing a path.
- A system's name cannot be changed, and a built-in relation type cannot be removed; those keys say so.
- A file that changed after the list was shown refuses the change, and the list shows it as it is.

## Waiting

| State | What shows |
|---|---|
| loading | none: the settings are read when the terminal UI starts |
| refreshing | the list follows the files, with the selection on the same row; an open prompt keeps its text |
| saving | the message on the last line, `saved` with `(committed)` when a commit was made |
