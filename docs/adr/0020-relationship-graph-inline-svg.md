# 0020. Relationship graph drawn by mermaid and shown inline
Status: Accepted
Date: 2026-11-14
Specs: WEB-014

## Context
Item pages draw a graph of an item's relations with the mermaid.js that already draws diagrams (ADR 0019). Its nodes must link to the related items' pages. ADR 0019 shows every diagram as an `<img>`, which runs no script but also follows no link, so the graph cannot be an image. Unlike a diagram in a file, the graph's mermaid source is written by devkit; only the titles and references in it come from files.

## Decision
The server generates the graph's mermaid source from the item's relations. Every title and reference goes into a quoted node label with each character other than a letter, digit or space written as a mermaid entity code (`#34;`), so no file text can end a label, add a node or edge, or open a markdown string. Node links are `click` lines whose URL the server builds from the item's system, kind and ID, percent-encoded as item links elsewhere. The page renders the source with the same strict mermaid settings as other diagrams, once per theme, and inserts both SVGs into the page; CSS shows the one matching `prefers-color-scheme`.

Diagrams written in files stay images, as ADR 0019 decides.

## Alternatives
- An image with an HTML image map or links beside it: keeps ADR 0019's rule for every diagram, but positions come from mermaid's SVG, so the map would be read out of the same untrusted SVG it avoids inserting.
- Drawing the graph as SVG by hand in `app.js`: safe by construction and themeable with the page's CSS variables, but a layout to write and keep, where mermaid already lays out graphs.
- Generating the source in the page from the relations JSON: the escaping would have no Rust test.

## Consequences
- What keeps a file's text out of the graph's structure is the server's escaping, covered by tests; mermaid's strict security level and sanitizer, and the page's CSP, stand behind it.
- The graph's SVG is in the page, so its links work and its text can be selected.
- Pages with relations load mermaid.js, which before only pages with a diagram did.
