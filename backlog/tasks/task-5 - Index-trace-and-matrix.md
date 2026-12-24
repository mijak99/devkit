---
id: TASK-5
title: Index, trace and matrix
status: Done
assignee: []
created_date: 2026-11-12 15:40
updated_date: '2026-11-13T18:55:00Z'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-4
priority: medium
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
SQLite index under .devkit/ with incremental refresh, petgraph queries, and the trace and matrix commands. Lift what fits from openreq's vaultgraph.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Deleting .devkit/ and rerunning any command gives identical results
- [x] #2 trace follows relations across systems to --depth (TRACE-001)
- [x] #3 matrix lists gaps as in the TRACE-002 scenario
- [x] #4 trace and matrix output text, markdown and JSON (TRACE-003)
- [x] #5 Benchmark: task list over 5,000 generated tickets under 50 ms with a warm index (CLI-005; moved from TASK-3, which lists from files)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: TRACE-001..003
Risk: ambiguity low, impact low, reversibility easy, UI none

Design: discovery split into sources (directory entries only), parse (one file to a cacheable FileRecord) and assemble (hash-map resolution, adjacency lists). The index caches FileRecords in .devkit/index.db keyed by system+path, modification time and size; a stamp of record format, binary version and devkit.toml hash empties it on change. Index errors fall back to reading every file with a warning. ADR 0006 mentions content hashes; mtime+size is used instead, since hashing means reading every file.
trace/matrix keep one direction per chain (vaultgraph's find_items_directed): mixing directions links nearly everything through shared ADRs. matrix uses BFS (shortest path, stops at target kind); trace DFS to --depth. petgraph not added: adjacency lists and a BFS cover it.
Ticket fields moved onto Item (Item::ticket), so task list reads no ticket file.
CLI-005 (release, this machine, warm index, 5,000 tickets, end to end incl. process start): first version 56 ms; after list stopped building a JSON value per ticket, 28 ms. Open alone: walk 4 ms, SQLite load 4 ms, record decode 10 ms, assemble ~8 ms. Timing test is #[ignore]: cargo test --release -p devkit-cli -- --ignored.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
SQLite index under .devkit/ caching per-file parse results (mtime+size, rebuilt on binary/format/config change, safe to delete), trace (both directions, to --depth, across systems) and matrix (gaps, --future) with plain, markdown and JSON output. task list over 5,000 tickets: 28 ms warm in release.
<!-- SECTION:FINAL_SUMMARY:END -->
