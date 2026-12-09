---
id: TASK-69
title: Close achieved milestones from Planning
status: Review
assignee: []
created_date: '2026-11-29T18:35:00Z'
updated_date: '2026-12-09T19:17:00Z'
labels:
  - feat
milestone: m-1
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Closing a milestone is its own planning action, unrelated to releases.

Agreed behaviour:
- Planning marks a milestone All done when it has at least one ticket and all its tickets are Done, and offers Close. devkit never closes one by itself.
- Closing moves the milestone file to backlog/archive/milestones; its tickets keep their milestone value.
- To close with unfinished tickets, they are first moved to another milestone or cleared.
- Closed milestones are hidden from Planning by default; misspelled or unknown milestone values still get a column (WEB-011).
- Archiving a milestone is allowed when all tickets naming it are Done (WEB-009 refuses it while completed tickets name it); it stays refused with unfinished ones, and the rename protection stays.
- No CLI command until needed.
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
Triage: feat, spec required, UI adjust. Gate: behaviour agreed with the user, no ADR, reversible. Spec: WEB-009 (archive allowed when only finished tickets name the milestone, rename protection unchanged, scenario), WEB-011 (All done, Close, closed milestones hidden, scenario). Design: planning-ux.md, web.md.
Done: settings::milestones lets an archive pass when every live ticket naming the milestone has the system's last status; settings::close_milestone and add_milestone build the changes; POST /api/milestones/<system>/<id>/close; planning column JSON has all_done (ticket count > 0 and done == total); a closed milestone's ID or title gets no column unless Show archived is on (then the value shows as an unknown-value column); Close button asks first. No CLI command, as agreed.
Verified in headless Chrome against a scratch repo (All done, Close moved the file to archive/milestones, ticket unchanged).
Review: no blockers; added a rename-protection test and trimmed status comparison. Left: with Show archived on, a closed milestone appears as a plain value column without progress.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Planning marks a milestone All done when it has tickets and all are finished, and Close archives it; its tickets keep their milestone value and the milestone leaves the view (Show archived brings the value back). Archiving in Settings follows the same relaxed rule: finished tickets no longer hold a milestone, unfinished ones do, renames stay protected. Committed with TASK-68 as 46e52d0; checks pass.
<!-- SECTION:FINAL_SUMMARY:END -->
