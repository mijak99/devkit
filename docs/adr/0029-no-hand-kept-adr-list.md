# 0029. ADRs are found through devkit, not a list in architecture.md
Status: Accepted
Date: 2026-12-24
Specs: CLI-012, LINK-007

## Context
Flow's convention is that every ADR is added to a `## Decisions` list in `docs/design/architecture.md`. The list repeats what `docs/adr/` holds and is kept by hand, and it had drifted: 7 of the first 28 ADRs were missing from it and nothing reported that.

## Decision
- `architecture.md` has no list of ADRs. This deviates from `flow:adr` and `flow:design`.
- `devkit adr list` gives the overview, with each ADR's status read from its file.
- A design document links an ADR in the text where the decision explains something. devkit reads those links, so `trace` on an ADR shows the documents that rest on it and `matrix adr design` shows the ADRs that reach none.

## Alternatives
- A check that the list is complete: it would keep the copy correct, but the copy adds nothing to what the files and `adr list` say.
- Generating the list into the document: a file change for every ADR, with the same content as the command.
- An `ADR:` header line in design documents: another list by hand, beside links the text already has.

## Consequences
- Without devkit, the overview is the `docs/adr/` folder, whose file names carry number and title but not status.
- An ADR no design document links to is not an error; `matrix adr design` shows it when someone asks.
- Until the flow skills change, they still tell agents to add the list, so `CLAUDE.md` says not to.
