---
id: TASK-48
title: 'Separate releases from milestones: releases are annotated git tags, listed and created from the CLI'
status: In Progress
assignee: []
created_date: '2026-11-16T08:02:00Z'
updated_date: '2026-12-07T20:20:00Z'
labels:
  - feat
dependencies:
  - TASK-67
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Milestones are for planning; releases record what has shipped. A version and a milestone are unrelated: any number of releases, or none, can be made on the way to a milestone, and one release can hold work from several milestones or none.

Agreed behaviour:
- A release is a git tag following the system's tag pattern; hand-made tags count. Unreleased is everything since the latest tag.
- CLI: release list <system>; release notes <system> [version] (no version = unreleased); release create <system> <version>. release diff and --milestone are removed (REL-002 and REL-005 go).
- Creating a release only creates a local annotated tag on HEAD: no file change, commit or push; show the command that pushes the tag. Version numbers in files such as Cargo.toml are bumped and committed beforehand.
- The release notes can be edited before releasing and live only in the tag message. A tag without a message gets generated notes.
- Required: at least one unreleased change, and an unused semver version higher than the latest. Warn that uncommitted changes are not included.
- Suggested version: major for a breaking change (minor while on 0.x), minor for a feat, otherwise patch. The person decides.
- Releasing neither changes nor offers to close milestones.
- Composite releases (REL-006) are unchanged. Patching older release lines is out of scope.

Record "releases are tags, independent of milestones" as an ADR. The workflow stays in flow (ADR 0011).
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
Triage: feat; spec required. Risk: ambiguity low (behaviour agreed with the user), impact radius high (CLI and JSON contract: release diff removed), reversibility easy; UI adjust (web release view loses the milestone and planned sections; the full Releases page is TASK-68).
Stop-gate B: a new ADR (0025) is proposed, so implementation waits for approval.
<!-- SECTION:NOTES:END -->
