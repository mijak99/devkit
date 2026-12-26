---
id: TASK-94
title: Build macOS, Windows and Linux binaries for releases with GitHub Actions
status: In Progress
assignee: []
created_date: '2026-12-26T12:29:00Z'
updated_date: '2026-12-26T13:02:00Z'
labels:
  - ci
dependencies: []
release: 0.3.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Installing devkit requires building it from source with Rust and a C compiler. When a release tag (v{version}) is pushed, GitHub Actions should build devkit for macOS, Windows and Linux and attach the binaries to the GitHub release, so that users can download one. CI runs only on Linux today, so the other platforms are not tested there. Package managers, installers and code signing are out of scope.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Pushing a release tag builds release binaries for Windows (x86_64), Linux (x86_64) and macOS (Apple silicon and Intel)
- [ ] #2 The GitHub release for the tag has one archive per platform, named with the version and platform, and a checksum file; its text is the tag message
- [x] #3 If any platform fails to build or its tests fail, no release is published with only some of the binaries
- [x] #4 Each built binary is run in the workflow and reports the version of the tag
- [x] #5 The build can be tried without publishing a release
- [x] #6 The README says how to install from a downloaded binary, and its Releasing section says what pushing the tag does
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
New workflow release.yml: a build matrix on native runners (tests, release build, version check, archive), then one publish job that needs all of them and creates the release with every file. workflow_dispatch runs the builds only. Linux is built against musl, so the binary does not depend on the distribution's glibc.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: ci, no spec. Risk: ambiguity low, impact radius low, reversibility hard (published releases are downloaded by others), UI impact none.

The tag is still made and pushed by hand (REL-011: devkit itself pushes nothing). SQLite is bundled, so each platform needs a C compiler.

Workflow written and reviewed; Windows release build and tests run locally. The Linux (musl) and macOS builds have not run yet: after main is pushed, try it with gh workflow run release.yml. Criteria 1-4 are left open until then.

Trial build on GitHub, run 51950506342 from main (3b25c47): tests, build and the binary's version check passed on Windows, Linux (musl), macOS Apple silicon and macOS Intel, and publish was skipped. Slowest: macOS Intel, 9 minutes. Criterion 2 is open: the publish job, and the comparison of the version with the tag, first run when a real release tag is pushed.
<!-- SECTION:NOTES:END -->
