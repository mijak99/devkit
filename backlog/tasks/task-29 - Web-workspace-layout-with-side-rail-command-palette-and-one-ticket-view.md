---
id: TASK-29
title: 'Web: workspace layout with side rail, command palette and one ticket view'
status: Done
assignee: []
created_date: '2026-11-14T19:13:00Z'
updated_date: '2026-11-14T19:55:00Z'
labels:
  - feat
milestone: m-1
dependencies: []
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rework the web UI chrome and ticket flow (direction B of the UX review). Replace the top bar and two-row filter strip with a left rail (Board, Planning, Releases, Search, Settings, system switcher) and a slim header. A command palette (Ctrl+K) replaces the search box and Kind select. Clicking a card opens a split view: board on the left, ticket reader on the right. The edit panel and the item page become one ticket component with a read mode and inline editing, so there is no Edit button, no Open page link and no second layout. Start with a shared design-token layer (type and spacing scales, status and priority colours, focus rings, toasts) applied to the existing views, so each later step is shippable. Also stop live refresh from resetting scroll position and focus.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A design-token layer (type scale, spacing scale, status and priority colours, focus rings, toast messages) is applied to every existing view, in light and dark
- [x] #2 A left rail holds Board, Planning, Releases, Search, Settings and the system switcher; the top bar and the second filter row are gone, and filters sit in one row of chips
- [x] #3 Ctrl+K opens a command palette that searches tickets, requirements, ADRs and design docs, filters by kind, and opens the chosen item
- [x] #4 Clicking a card opens a split view with the board kept beside a ticket reader; the edit panel and the item page are one component with read and inline edit modes
- [x] #5 Ticket fields edit inline with the existing save, conflict and dirty-state behaviour kept (WEB-005); no confirm() dialogs for discard
- [x] #6 Live refresh keeps scroll position and focus
- [x] #7 web-ux.md, planning-ux.md and the web specs describe the end state, and the cargo fmt, clippy and test checks pass
- [x] #8 A Theme button cycles System, Light and Dark, kept per browser and applied before paint; diagrams and the relation graph follow it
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
1 tokens on existing views; 2 rail, header, filter chips; 3 command palette (WEB-015); 4 one ticket reader, per-field save (docs/design/web-workspace-ux.md); 5 refresh keeps scroll/focus; then fold the layout parts into web-ux.md and planning-ux.md and delete what the new doc replaces.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built as one change because the token layer, rail and reader share the stylesheet and script. Design: docs/design/web-workspace-ux.md. Deviations from that design: priority is read-only (task edit has no priority flag); the settings sub-navigation jumps to a section instead of showing one at a time; a stale field shows its conflict in a notice above the form. Settings keeps its own Save/Revert and its discard prompt. The ticket API now returns each text section rendered (html), so the reader renders Markdown on the server as ADR 0018 does; no new ADR. Verified in headless Chrome against a copy of this repo: per-field save of status, milestone, description and acceptance criteria; stale save with Keep mine; in-place update after an external edit; new ticket; Esc; full page; 420px width; scroll and focus kept across a live refresh. Not verified: light theme; the relation graph's nodes did not show in a dark-theme screenshot of a requirement page, and I did not check whether that predates this change.

Theme toggle added to this ticket. Light, Dark and System checked in headless Chrome. Diagrams are now two images (t-light, t-dark) shown by the theme, not a picture element, so they follow the toggle. This also fixed TASK-31's invisible nodes: Mermaid gives flowchart nodes the class default, and the old .graph .default rule hid them all in dark mode.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Replaced the top bar, filter row and edit panel with a left rail, header filter chips, a Ctrl+K command palette (WEB-015) and one ticket reader that shows beside the board or full width, with per-field saving and the WEB-005 conflict flow. Added a token layer (type and spacing scales, status and priority colours, focus rings, toasts) to every view. Live refresh keeps scroll and focus. Checks pass: fmt, clippy -D warnings, cargo test --all, devkit check.
<!-- SECTION:FINAL_SUMMARY:END -->
