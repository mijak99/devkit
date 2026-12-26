---
name: flow-design
description: Create or update design documentation in docs/design/ - a main architecture.md plus separate documents for large subsystems or complex interactions. Use when a feature changes structure, adds a component/integration, when a user-facing feature needs a UX design (<feature>-ux.md), or when architecture docs are missing or stale.
---

# Design

How the system satisfies the specs. Location: `docs/design/`.

## Layout

```
docs/design/
  architecture.md          # main doc: context, components, data flow; ADRs linked where they explain something
  <subsystem>.md           # one per large subsystem
  <interaction>.md         # one per complex cross-component interaction (sequence, failure modes)
  <feature>-ux.md          # one per user-facing feature: screens, states, interactions, copy
```

Writing or updating a `-ux.md`: first read `ux.md` in this skill's directory (its rules apply only to those docs).

## Rules

- `architecture.md` stays an **overview that fits on a few screens**. When a section grows past about a page or has its own internal components, move it to its own file and leave a 2-3 line summary and link.
- Each doc starts with `Specs: AUTH-001, AUTH-002` (the requirement IDs it realises, or a capability code such as `AUTH` for all of them). No ticket IDs, in the header or in prose: the commits' `Task:` trailers link tickets to the docs they change. In prose, link the ADR or requirement ID instead.
- **Describe the system as it stands once the change lands, never the change itself.** A reader who never saw the old version can't tell there was one: no "previously", "used to", "no longer", "now", "the new X", "replaces Y", "before this change", no before→after numbers. The delta (what changes, steps, migration, measured gains) goes in the ticket's plan and notes; the reason for a choice goes in an ADR, linked from the doc. Something left out on purpose is stated as a constraint: "there is deliberately no X ([ADR](…))".
- Cover: responsibilities, boundaries/interfaces, data and state, failure modes, constraints. Skip anything the code states plainly.
- **Write at the level of decisions, not details.** Test each sentence: would a routine refactor or tuning PR make it wrong? Then leave it out. No parameter names, file paths, step-by-step internals or tuning values; point to the file instead (a short "Where to look" list). A value that is a deliberate choice is stated as the decision and its reason ("kept below the broker's redelivery timeout"), with the number left to the code or an ADR.
- Diagrams as Mermaid in the markdown.
- **Read the existing docs before editing**, only the sections the change touches: find them with `grep -n` or `devkit search` and read those ranges, not the whole file. Rewrite the affected sections in place; do not append change logs.
- If the change alters an architectural decision (a structure, technology, boundary or contract you would have to justify later), invoke `flow-adr` and link the ADR's file in the text it explains (`[ADR 0007](../adr/0007-storage.md)`).
- **Keep no list of ADRs** in any design doc: it repeats `docs/adr/` and drifts. Where `architecture.md` still has a `## Decisions` list, move each link that explains something into the text it explains, then delete the list. Overview: `devkit adr list`.

## architecture.md skeleton

```markdown
# Architecture
Specs: <capabilities covered>
## Context          (what the system is, who/what it talks to)
## Components       (one line each, link to subsystem docs; UX docs hang off those, not here)
## Data & state
## Cross-cutting    (errors, config, observability)

<!-- ISO27001 hook: optional `## Threat notes` section (trust boundaries, data classification) added by compliance overlay. -->
```