---
id: TASK-97
title: Install devkit from the GitHub release with one command
status: In Progress
assignee: []
created_date: '2026-12-26T12:57:00Z'
updated_date: '2026-12-26T13:00:00Z'
labels:
  - feat
dependencies:
  - TASK-94
release: 0.3.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The README should have a one-liner that safely installs the devkit binary from the GitHub release: one for macOS and Linux (sh) and one for Windows (PowerShell). It picks the right archive from those TASK-94 publishes, so that nobody needs Rust or has to choose, unpack and place a file by hand. Package managers and a self-update command are out of scope.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The README shows one command for macOS and Linux and one for Windows, each installing the latest release on a machine without Rust
- [ ] #2 The operating system and processor are detected; an unsupported combination stops with a message that points to building from source
- [ ] #3 Everything is downloaded over HTTPS from this GitHub repository, and the archive is checked against the published SHA-256 checksum before it is unpacked; a mismatch or missing checksum installs nothing
- [ ] #4 It installs for the current user without sudo or administrator rights, and says where the binary went
- [ ] #5 If the install folder is not on PATH, it says how to add it, or adds it and says so
- [ ] #6 A failed or interrupted run, including a partly downloaded script, leaves an existing installation working
- [ ] #7 Running it again upgrades to the latest release, and a specific version can be chosen
- [ ] #8 The README links to the script source and to the manual download for those who do not want to pipe a script into a shell
- [ ] #9 CI runs the install on Windows, macOS and Linux and checks that the installed devkit reports the expected version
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
install/install.sh and install/install.ps1; tests in crates/devkit-cli/tests/install.rs against a local server (tiny_http); release.yml publishes the scripts, attests archives and scripts, and runs the README commands after publishing; README Install section. Spec, ADR 0031 and design are written and wait for approval before implementation.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat, spec required. Risk: ambiguity low, impact radius high (runs on users' machines), reversibility easy, UI impact none.

To decide in design: a checksum from the same release catches damaged downloads, not a compromised release. GitHub artifact attestations would cover that, but verifying them needs the gh CLI on the user's machine. On Windows a running devkit.exe is locked, which matters for upgrades.

Spec: INST-001..009. Stop-gate: impact radius Stop (runs on users' machines), testability Stop in part (the real install needs a published release), new ADR 0031.
<!-- SECTION:NOTES:END -->
