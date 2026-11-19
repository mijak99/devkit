# 0022. The relationship graph is a model in core that each UI draws
Status: Accepted
Date: 2026-11-19
Specs: WEB-014, TUI-009

## Context
ADR 0020 has the web server generate the item page's graph as mermaid source from the item's relations. The rules that decide what the graph holds were written inside that generator: which related items are drawn and in what order, the lifecycle direction and reverse names of `implements`, `verifies`, `covers` and `supersedes`, the 25-item limit, and when a ticket counts as done. The terminal board draws the same relations and must follow the same rules, but cannot draw mermaid.

## Decision
- Core holds the graph as a model, `star::star`: the related ends drawn, one edge per relation with the name it carries and its side, the count of ends beyond the limit, and which tickets are done. `star::label` names an item (system-qualified across systems, title cut to 40 characters, status).
- The web server writes that model as mermaid exactly as ADR 0020 describes, and the terminal board lays it out as boxes and arrows or, on a narrow screen, as a list. Neither decides what the graph contains.
- A relation type that should be drawn later-first is still named in a list in core, as it was in the generator.

## Alternatives
- The terminal parses the mermaid source: couples it to the escaping and node numbering of a format it does not draw.
- A second copy of the rules in the terminal crate: the two would drift, which ADR 0017 exists to prevent for writes and applies equally to what each UI shows.

## Consequences
- A change to the graph's rules, such as a new later-first type, changes the web page and the terminal together.
- The web graph's source is unchanged, so ADR 0020 stands.
