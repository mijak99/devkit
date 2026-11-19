# 0023. Behaviour belongs to the engine; settings configure the engine; a UI only presents
Status: Proposed
Date: 2026-11-19
Specs: CLI-010, TUI-010, WEB-018

## Context
`auto_commit` is a setting of a repository's `backlog/config.yml`, yet only the CLI applied it. The web board and the terminal board wrote the files and left them uncommitted, because each UI decided for itself what to do after a write. The commit helper lived in the CLI crate, and each new UI had to remember to call it. A setting says what devkit does with a repository, not what one way of reaching devkit does.

## Decision
- What happens to the repository when a ticket changes (validation, the ordering rules, which files are written, whether and how they are committed) is decided in core. A UI turns a person's action into a core operation and shows the result.
- Ticket changes are written by one operation, `tickets::save`: it writes the files together, refuses if one differs from what the change was based on, and commits exactly those files as `auto_commit` and `bypass_git_hooks` direct. No UI writes ticket files or runs git itself. When git refuses, the files stay written and each UI tells the person in its own way.
- Settings in `backlog/config.yml` and `devkit.toml` apply to every UI alike. The exceptions are settings that name one UI: `default_port` and `auto_open_browser` belong to the web server. A new setting states which kind it is.
- A feature one UI lacks (the terminal board has no archive) is a gap to close, not a different behaviour: it never changes what the engine does.

## Alternatives
- Each UI calls the commit helper after its own writes: what was done, and forgotten twice.
- The UIs run the CLI: a process and a text format to parse for every action, and none of the engine's types; ADR 0017 chose shared core operations instead.

## Consequences
- A new UI gets the behaviour by calling `tickets::save`, and a test of its writes asserts the commit.
- Operations that are not ticket changes (`renumber`, which only the CLI offers, and the web's settings editor) are outside this decision until they gain a second UI or a rule of their own.
