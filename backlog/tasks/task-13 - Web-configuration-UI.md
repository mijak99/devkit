---
id: TASK-13
title: Web configuration UI
status: Done
assignee: []
created_date: '2026-11-12 15:40'
updated_date: '2026-11-13T20:36:00Z'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-11
priority: medium
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Edit statuses, labels, milestones, systems, relation types and tag patterns through core validation.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each listed setting can be viewed and changed (WEB-009)
- [x] #2 An invalid change (e.g. removing a status in use, duplicate system path) is refused with the reason (WEB-009)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. core: config.yml line rewrite (statuses, default_status, labels) with in-use checks; milestone add/rename/archive; devkit.toml edit via toml_edit (new dependency) with Config::parse plus 'items keep their system, relations keep their type' check (Workspace::sources/parse from a given Config).
2. web: GET /api/config, PUT /api/config/<system>/backlog, /<system>/milestones, /devkit; 409 stale, 422 refused.
3. ui: #/settings page per docs/design/web-ux.md#settings, one Save/Revert per section.
4. tests: core unit tests per rule (WEB-009 scenarios), web API tests for refusal and stale version, one test fixing section order.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: WEB-009
Risk: ambiguity low, impact low, reversibility easy, UI new

Design: WEB-009 scenarios added; web-ux.md Settings section and web.md Configuration section written. Gate B stop: new UX section, new dependency toml_edit, and ADR 0008 says the CLI gets every web operation too.

Built core::settings (config.yml line rewrite, milestone files, devkit.toml via toml_edit with an items-keep-their-system and relations-still-read check), PUT/GET /api/config, and the #/settings page. ADR 0017 supersedes 0008: configuration has no CLI command (agreed at Gate B). The repository stamp now includes each system's config.yml, so settings edits made elsewhere reach open pages. Removing a system orphans its items rather than rehoming them (each system reads its own backlog/), so that is the error a removal gets. Smoke test on a copy of this repo: saving unchanged settings wrote nothing (devkit.toml comments kept); removing Review was refused naming its tickets. Not checked in a browser: the browser tools were disconnected.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Settings page (WEB-009): statuses, default status, labels and milestones per system, plus systems, tag patterns and relation types, each section saved on its own through core::settings. A save is refused with the reason when the file would not load or would change what existing files mean (a status, label or milestone in use; an item losing its system; a relation no longer read), and with 409 when the file changed since it was shown. Spec scenarios added to WEB-009; web-ux.md Settings and web.md Configuration sections; ADR 0017 (supersedes 0008); new dependency toml_edit.
<!-- SECTION:FINAL_SUMMARY:END -->
