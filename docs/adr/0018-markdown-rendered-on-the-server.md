# 0018. Markdown rendered on the server with pulldown-cmark
Status: Accepted
Date: 2026-11-13
Specs: WEB-010

## Context
Item pages show tickets, requirements, ADRs and design documents, all Markdown. Read as source they are hard to scan, so the page renders them. The UI is plain embedded JavaScript with no build step and no external runtime (ADR 0015), and the files can hold anything someone committed, so rendering must never turn the file's HTML into live markup. Item IDs in the text should link to their pages, and only the server knows which words are IDs.

## Decision
The server renders Markdown to HTML with `pulldown-cmark` and returns it beside the source; the page inserts it. Raw HTML from the file is turned into text and links keep only safe schemes during rendering, and IDs are resolved with the workspace while the text is walked. Every response carries a Content-Security-Policy allowing only the page's own script.

## Alternatives
- Rendering in the browser with a library (marked, markdown-it) plus a sanitizer (DOMPurify): two vendored scripts to keep current, and IDs would need a second request or a list of every ID sent to the page.
- A hand-written Markdown renderer in `app.js` building DOM nodes: safe by construction, but tables, nested lists and code fences are a parser to maintain.
- `comrak`: fuller GitHub Markdown, but a larger dependency than this needs.

## Consequences
- One small, widely used crate is added; no JavaScript dependency.
- Safety rests on the renderer's event filter, covered by tests, with the CSP behind it.
- What GitHub would render as HTML (`<details>`, `<br>`) shows as text here.
