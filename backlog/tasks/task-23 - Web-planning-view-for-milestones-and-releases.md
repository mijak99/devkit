---
id: TASK-23
title: Web planning view for milestones and releases
status: Done
assignee: []
created_date: '2026-11-13T19:25:00Z'
updated_date: '2026-11-13T21:12:00Z'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-13
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A separate web view for planning milestones and releases, apart from the settings page. Settings keeps only the bare milestone list (add, rename, archive); planning happens here.

The view shows each milestone's tickets and progress, lets a person assign tickets to milestones and move them between milestones, and shows a release's planned content against what shipped (REL-002, REL-003, REL-005), with its release notes (REL-004).

Scope, spec and UX design are decided when the ticket is picked up.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Milestones can be planned in their own web view: tickets assigned, moved between milestones and their progress shown
- [x] #2 A release's planned and shipped content and its notes can be viewed in the web UI, matching `release` in the CLI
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
1. Spec: WEB-011 (milestone planning), WEB-012 (release view) in docs/specs/web.md. UX: docs/design/planning-ux.md.
2. Core releases.rs: move the CLI's ticket sorting, class grouping and diff lists into core (Release::groups, Release::diff) so CLI and web give the same content; add releases::versions(ws, system), the tagged versions newest first. CLI output unchanged.
3. Web API: GET /api/planning?system=&completed=&archived=&<filters> (milestone columns, progress over active+completed tickets, cards); GET /api/release/<system>[/<version>]?milestone= (versions and milestones for the form; with a version, the release as release notes + diff give it).
4. Moving a card between milestones uses the existing GET + PUT /api/tickets (TicketEdit.milestone), so the bytes are task edit --milestone's; no new write path.
5. app.js/index.html/app.css: Planning nav link, #/planning and #/release views. Tests in crates/devkit-web/tests/web.rs naming WEB-011/012, one for the column order planning-ux.md fixes.
6. Docs: web.md API table and shape, web-ux.md layout (Planning link; settings milestones point to planning), releases.md (shared grouping in core).
No migration; no ADR (read-only API over existing core, writes through the existing edit path).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Raised while delivering TASK-13: planning milestones and releases is wanted as its own UI later, not as part of the settings page. Needs triage (spec and UX design) when picked up.

Planning: GET /api/planning groups tickets into milestone columns (no milestone, active milestones by ID, then unknown values); progress counts active and completed tickets, done = last configured status, so on this repo m-1 shows 15 of 18 (archived TASK-21 not counted, while release planned lists 19 including it, as the CLI does). Moving a card reuses GET + PUT /api/tickets with milestone set, so no new write path.
Releases: the CLI's sorting, class grouping and diff moved into core (Release::groups, Release::diff, releases::by_id) plus releases::versions; CLI output unchanged (release_commands test). GET /api/release/<system>[/<version>].
Fix found on the way: with --milestone m-1, a ticket naming the milestone by title (milestone: MVP) was not planned, while without --milestone it was. by_item now matches by ID or title; the core test expectation changed accordingly (TASK-2 names m-1 by title). Without this the planning column's Release link would contradict the column.
Commit item pages are found by hash alone, since a release lists commits without their system.
Not done: composite releases in the web (REL-006); live refresh when only a tag is added (stamp does not cover refs). UI checked by node --check and the API against this repo; not clicked through in a browser (browser unavailable).

Review: the milestone column's link reads "Release view", not "Release", which looked like an action; planning_order_in_the_page checks the label.

Review: release notes showed [object HTMLHeadingElement]: el() flattened children one level and the notes nest two (sections of [h3, ul], and the requirement list in each item). el() now flattens at any depth, which fixes every view at once; checked by rendering releaseBody with a DOM stub.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Web planning view (#/planning): milestone columns per system with tickets, progress bars and drag-to-assign; release view (#/release/<system>/<version>) showing planned vs shipped and release notes from the same core lists the CLI prints. Spec WEB-011/012, UX docs/design/planning-ux.md. Also fixes --milestone ignoring tickets that name the milestone by title.
<!-- SECTION:FINAL_SUMMARY:END -->
