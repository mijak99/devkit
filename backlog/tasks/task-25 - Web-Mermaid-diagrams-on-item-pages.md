---
id: TASK-25
title: 'Web: Mermaid diagrams on item pages'
status: To Do
assignee: []
created_date: '2026-11-13T20:35:00Z'
updated_date: '2026-11-13T20:35:00Z'
labels:
  - feat
dependencies:
  - TASK-18
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Design docs and ADRs can hold ```mermaid blocks. Item pages (WEB-010) show them as code; draw them as diagrams instead. The renderer must ship inside the binary with no CDN (ADR 0015), and pass the page's CSP (script-src 'self'). Options to weigh: vendoring mermaid.js (about 3 MB, rendered in the browser) or rendering SVG on the server. This needs an ADR either way.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A mermaid code block on an item page shows as a diagram, following the light or dark theme; Source still shows the text
- [ ] #2 Diagrams render offline: nothing is fetched from outside 127.0.0.1
- [ ] #3 A diagram cannot run script or load anything from the file (strict security level; CSP not loosened for script)
- [ ] #4 A diagram that does not parse shows its source and the error, not a blank
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
