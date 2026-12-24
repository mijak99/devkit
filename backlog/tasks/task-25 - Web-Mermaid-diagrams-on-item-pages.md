---
id: TASK-25
title: 'Web: Mermaid diagrams on item pages'
status: Done
assignee: []
created_date: '2026-11-13T20:35:00Z'
updated_date: '2026-11-14T19:08:00Z'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-18
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Design docs and ADRs can hold ```mermaid blocks. Item pages (WEB-010) show them as code; draw them as diagrams instead. The renderer must ship inside the binary with no CDN (ADR 0015), and pass the page's CSP (script-src 'self'). Options to weigh: vendoring mermaid.js (about 3 MB, rendered in the browser) or rendering SVG on the server. This needs an ADR either way.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A mermaid code block on an item page shows as a diagram, following the light or dark theme; Source still shows the text
- [x] #2 Diagrams render offline: nothing is fetched from outside 127.0.0.1
- [x] #3 A diagram cannot run script or load anything from the file (strict security level; CSP not loosened for script)
- [x] #4 A diagram that does not parse shows its source and the error, not a blank
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Vendor mermaid.js 11.17.2 (npm integrity checked) in devkit-web/src/ui, serve it at /mermaid.js; app.js loads it only when a page has a language-mermaid block, renders each block with the default and dark themes (strict, SVG labels) and swaps the <pre> for a <picture> of two data: SVG images; a parse error keeps the <pre> and adds the message. Spec WEB-013, ADR 0019, web.md and web-ux.md updated.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Chose vendored mermaid.js over server-side mermaid-rs-renderer (early-stage output, ~37 crates, writes a font cache under the home dir). Took 11.17.2 (3.5 MB) over 12.3.0 (5.5 MB). No eval/new Function in the bundle; its fetch( calls are KaTeX parser methods.

Checked in headless Chrome over CDP against devkit serve: architecture.md's flowchart draws in light and dark; a broken block shows its text and 'Parse error on line 4 ...'; labels holding <img src=... onerror=...>, <a href> and <b> render as text, the SVGs hold no script, and no request leaves 127.0.0.1 (no beacon fetched). Mermaid parses label text as HTML while measuring; Chrome logs a CSP block of the inline handler there, so the CSP is doing its job as second guard.

Binary grows by ~3.5 MB; tiny_http sends /mermaid.js chunked.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Mermaid blocks on item pages are drawn as diagrams by vendored mermaid.js 11.17.2, loaded only on pages with a diagram, shown as SVG images in light/dark via prefers-color-scheme; parse errors show the source and message. Spec WEB-013, ADR 0019.
<!-- SECTION:FINAL_SUMMARY:END -->
