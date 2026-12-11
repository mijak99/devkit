---
id: TASK-68
title: Web Releases page, and New milestone in Planning
status: Review
assignee: []
created_date: '2026-11-29T18:35:00Z'
updated_date: '2026-12-11T17:47:00Z'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-48
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Releases get their own rail entry: Unreleased (the default, no version to enter), past releases chosen from a list, and the release action (review contents, choose the version, edit the notes, release), with the same behaviour as the CLI.

The version and milestone form and the milestone columns' Release view links are removed. Planning keeps its milestone columns, progress and drag-to-assign, and gains New milestone. The board's milestone filter stays.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat, spec required, UI adjust (existing Releases rail entry, Unreleased default and version list were done under TASK-48; this adds the release action and New milestone). Gate: behaviour agreed with the user, no new ADR (ADR 0025 covers releases), reversible. Spec: WEB-009 (archive rule), WEB-011 (New milestone), WEB-012 (create release + scenario). Design: planning-ux.md, web.md.
Done: POST /api/release/<system> {version, notes} calls releases::create (CLI refusals, 422); unreleased release JSON carries generated notes; the page's last section Create release has Version (suggested prefilled) and Notes (generated prefilled), draft kept over refreshes and dropped when another address opens; on success the page opens the release with a notice (tag, commit, Nothing is pushed: git push <remote> <tag>, warnings). New milestone: details form per system in Planning, POST /api/milestones/<system> {title} via settings::add_milestone.
Verified in headless Chrome against a scratch repo: create release (tag with edited notes), New milestone, All done + Close.
Review: no blockers. Fixed: created notice also keyed by system, drafts cleared on navigation, New milestone form keeps its text over refreshes, design wording, extra tests. Left: two active milestones with the same title block add/close until fixed (clean() rejects duplicates); a refresh still drops the cursor position in the notes box; the milestone-less Settings page can still archive any milestone under the same rule.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The release page can create a release: pick the version (suggested one prefilled), edit the notes (generated ones prefilled), Create release tags HEAD exactly as `release create` does and the page says the tag is not pushed and how to push it. Planning gets New milestone. Checked in headless Chrome as well as by tests; 212 tests pass, fmt/clippy clean, devkit check has only the SYS-003 warning. Committed with TASK-69 as 46e52d0.
<!-- SECTION:FINAL_SUMMARY:END -->
