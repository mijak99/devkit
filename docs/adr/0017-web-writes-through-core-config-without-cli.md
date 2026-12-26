# 0017. The web UI writes through the core; configuration has no CLI command
Status: Superseded by 0033
Date: 2026-11-13
Specs: WEB-004, WEB-005, WEB-009
Supersedes: 0008

## Context
ADR 0008 put every web write behind a core operation the CLI also exposes, so the two cannot drift apart in file output. The configuration editor (WEB-009) edits `backlog/config.yml`, milestone files and `devkit.toml`. People and agents already change these by editing the files, and the flow skills never change configuration.

## Decision
The web server exposes core operations over a local HTTP API; the browser never writes files or formats markdown itself. Concurrent changes are detected by content hash and refused. Every ticket operation the web offers is also a CLI command. Configuration edits are core operations the web calls, with no CLI command: editing the file is the CLI path, and `devkit check` validates the result.

## Alternatives
- A `devkit config` command mirroring the web editor: a second surface to keep in step with the editor, for an operation nobody scripts.
- Browser-side file editing: faster to build, two serialisers.

## Consequences
- The same configuration rules apply whether a change comes from the web or a hand edit only where `Config::parse` and `check` enforce them; the in-use checks run only on web saves.
- A CLI command can be added over the same core operations when someone needs to script configuration.
