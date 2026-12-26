---
name: flow-adr
description: Record an Architecture Decision Record in docs/adr/ when a design change is made or an architectural decision is taken or reversed. Use whenever flow-design changes structure, technology, boundaries or contracts.
---

# ADR

Location: `docs/adr/NNNN-kebab-title.md`, `NNNN` = next 4-digit number (`devkit next adr`). Create the folder if missing.

## When

Write one when the change is hard to reverse or someone later will ask "why?": new/removed component, technology or library choice, changed boundary or contract, data model shift, deliberate trade-off. Not for routine implementation.

## Rules

- ADRs are **immutable once Accepted**. To change a decision write a new ADR with `Supersedes: NNNN` and set the old one to `Status: Superseded by MMMM` (the only permitted edit).
- Keep it to one page. Record alternatives actually considered, not hypotheticals.
- Link: affected `Specs:` IDs, affected design docs. In each affected design doc, link the ADR's file in the text the decision explains (`[ADR 0007](../adr/0007-storage.md)`), and point links to a superseded ADR at its successor; keep no list of ADRs. `devkit adr list` lists them with status and `devkit matrix adr design` shows those no design doc links to: link it, or leave it if no doc rests on it. No ticket line: the commit's `Task:` and `ADR:` trailers link the ticket to the ADR.

## Template

```markdown
# NNNN. Title
Status: Proposed | Accepted | Superseded by MMMM
Date: YYYY-MM-DD
Specs: AUTH-001
Supersedes: (optional)

## Context
Forces and constraints, briefly, including what the system did when the decision was taken. The ADR is where "before" belongs; specs and design docs describe only the result.

## Decision
What we do, in active voice.

## Alternatives
- Option: why not.

## Consequences
Good, bad, follow-ups.
```

Status is `Proposed` until the user confirms, then `Accepted`. When `flow-deliver` is in autonomous mode, mark `Accepted` only if the stop-gate was passed.