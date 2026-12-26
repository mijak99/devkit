# 0033. Every operation is in core and offered by every UI
Status: Accepted
Date: 2026-12-26
Specs: CLI-010, WEB-004, WEB-009, WEB-018, TUI-010
Supersedes: 0017

## Context
The command line, the web board and the terminal board call the same core operations (ADR 0017, ADR 0023), but each offers a different part of them. The terminal board has no archive, planning or releases. The web has no `check`, `matrix` or `renumber`. The command line cannot create or close a milestone, or order tickets within a column, so agents, who only have the command line, cannot either. ADR 0023 calls such a difference a gap to close, but no rule says which gaps count. ADR 0017 left all configuration, milestones included, out of the command line.

Some writes also bypass the shared commit path: the web's milestone and settings saves, and `renumber`.

## Decision
- Every change to repository data is one core operation, which validates, writes and commits as `auto_commit` and `bypass_git_hooks` direct. This extends ADR 0023 from ticket changes to milestones, settings and `renumber`. No UI writes these files, formats their Markdown or runs git for them. A change based on an outdated file is refused by content hash.
- The command line, the web and the terminal board each offer every operation. They present it in their own way; the result is the same.
- The exceptions are:
  - `init`, `hook`, `skills install`, `migrate`, `next` and `instructions` are only on the command line: they are setup, or serve scripts and agents.
  - Editing settings (statuses, labels, systems, relation types, tag patterns) has no command: editing the file is the command-line path, and `devkit check` validates the result. Milestones are not settings in this sense and get commands.
- A ticket that adds an operation to one UI adds it to the others, or names the follow-up tickets that do. A new exception needs an ADR.

## Alternatives
- The UIs run the command line: a process and a text format to parse for every action, and none of the engine's types. Core already gives one implementation of each write.
- Leave gaps to be closed on demand: what was done, and the terminal board fell behind with nothing saying so.
- A `devkit config` command: a second surface to keep in step with the settings editor, for something nobody scripts.

## Consequences
- An operation costs three presentations, so a feature that is not worth building three times is questioned before it is built.
- The gaps that exist are tickets in the backlog.
- `renumber` and settings saves make commits where `auto_commit` is on.
