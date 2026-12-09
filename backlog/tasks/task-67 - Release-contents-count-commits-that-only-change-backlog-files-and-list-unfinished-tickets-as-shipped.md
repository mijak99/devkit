---
id: TASK-67
title: Release contents count commits that only change backlog files, and list unfinished tickets as shipped
status: Review
assignee: []
created_date: '2026-11-29T18:35:00Z'
updated_date: '2026-12-09T19:17:00Z'
labels:
  - fix
milestone: m-1
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Releases list tickets as shipped that have not shipped: a chore(backlog) auto-commit carries a Task: trailer and changes files inside the system, so creating or editing a ticket ships it (seen with TASK-48 in release notes devkit 0.1.0).

Agreed behaviour:
- A commit that only changes Backlog.md files does not count towards a release.
- A ticket named by a counting commit is shipped when it is Done (the system's last configured status), otherwise it is listed as partly included. A ticket can appear in more than one release.
- Status is read as the ticket is now.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A ticket named only by commits that change Backlog.md files appears in no list of a release
- [x] #2 A ticket that is not Done and is named by a counting commit is listed as partly included, not shipped, by release notes (plain and JSON) and the web release view
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: fix; REL-003 states the wrong behaviour, so it is rewritten, with REL-004, REL-005 and WEB-012 following.
Risk: ambiguity low (behaviour agreed with the user), impact low-medium (release --json gains a field), reversibility easy, UI adjust.

Spec: REL-003 rewritten, REL-008 added, WEB-012 amended. No ADR.
Stop-gate: continued without stopping; behaviour was agreed beforehand. release notes --json and /api/release gain partly_included, an addition to schema v1.
On this repo, release devkit 0.1.0 (--milestone m-1) goes from 182 commits and 61 shipped to 74 commits and 50 shipped. TASK-35 is partly included. TASK-17 is Done but not shipped: no commit naming it changes anything here outside backlog/.
AC 1 reads "in no list": that means the commit list, shipped and partly included (REL-003 scenario); planned still comes from the milestone.
Review: blocker fixed (git quoted non-ASCII paths, so backlog-only commits with such names counted); the same fault in the commit-msg hook fixed after the re-review, with a failing test first; web.md, help text, test comments fixed. The hook fix was not re-reviewed.
Not clicked through in a browser; the page script passes node --check and its section order has a test.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Releases count only commits that change something outside the Backlog.md folders, list Done tickets as shipped and the other named tickets as partly included (CLI text and JSON, web release view). git paths are read raw, which also fixes non-ASCII file names in history and the commit-msg hook. 208 tests pass; fmt, clippy and devkit check are clean apart from the SYS-003 no-test warning, which is outside this change.
<!-- SECTION:FINAL_SUMMARY:END -->
