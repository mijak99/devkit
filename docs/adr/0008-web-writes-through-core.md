# 0008. The web UI writes through the core
Status: Accepted
Date: 2026-11-12
Ticket: TASK-11
Specs: WEB-004, WEB-005

## Context
The web UI creates, edits and moves tickets and edits configuration. Two write paths would drift apart in file output.

## Decision
The web server exposes the same core operations the CLI uses, over a local HTTP API. The browser never writes files or formats markdown itself. Concurrent changes are detected by content hash and refused.

## Alternatives
- Browser-side markdown editing: faster to build, two serialisers.

## Consequences
- Every web feature needs its core operation first; the CLI gets it too.
