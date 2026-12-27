---
id: TASK-35
title: Honour or reject unsupported backlog/config.yml keys (auto_commit first)
status: In Progress
assignee: []
created_date: '2026-11-14T20:56:00Z'
updated_date: '2026-12-27T09:37:00Z'
labels:
  - feat
dependencies: []
priority: medium
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
backlog/config.yml sets auto_commit: true, but devkit never reads it. BacklogConfig (crates/devkit-core/src/backlog.rs) parses only task_prefix, statuses, default_status, labels, definition_of_done, default_port and auto_open_browser. devkit task create/edit only write files and never commit; only devkit migrate commits, unconditionally. Ignored keys: auto_commit, bypass_git_hooks, remote_operations, check_active_branches, active_branch_days, date_format, max_column_width, project_name. auto_commit (and bypass_git_hooks with it) changes behaviour for Backlog.md users; the rest are Backlog.md features devkit lacks. Decide per key: implement, or document as unsupported and record the deviation in an ADR (CLAUDE.md: do not silently work around it).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 task create/edit/archive commit their change when auto_commit is true and leave the tree alone when false; bypass_git_hooks is honoured (--no-verify)
- [ ] #2 Every other ignored key is implemented, or listed as unsupported in a doc or ADR
- [ ] #3 A config key devkit does not support is reported, e.g. by devkit check, instead of silently ignored
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo clippy -- -D warnings passes
- [ ] #2 cargo fmt --check passes
- [ ] #3 devkit check passes
- [ ] #4 tests selected by flow-deliver pass
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
auto_commit and bypass_git_hooks implemented for the CLI ticket commands (CLI-010, design/cli.md Writing). Defaults are false, so existing repositories behave as before. Web writes do not commit. The other ignored keys (remote_operations, check_active_branches, active_branch_days, date_format, max_column_width, project_name) are still open: ACs 2 and 3.

Decision 2026-12-11 (ACs 2 and 3): remote_operations, check_active_branches, active_branch_days, date_format, max_column_width and project_name are unsupported; record that in an ADR. devkit check warns once per config.yml key devkit does not read (new rule, warning only). Remove those keys from this repo's backlog/config.yml.
<!-- SECTION:NOTES:END -->
