# 0024. The terminal board checks for changes on its own thread, and walks skip generated folders
Status: Accepted
Date: 2026-11-22
Specs: TUI-007, LINK-005

## Context
ADR 0015 chose a polled stamp over a file-event watcher because polling "the listing the index already makes costs a few milliseconds". ADR 0021 gave the terminal board the same poll, on the one thread that also handles keys. A `tests` pattern with `**` lists every folder below its base, `node_modules` included, so on a repository with thousands of files each poll takes long enough that the cursor lags: the check ran every 300 ms and a key waited for it.

## Decision
- **Own thread:** the terminal board takes the stamp on a thread that sends it over a channel every 300 ms. The key loop never reads the repository to detect changes; it reloads when a received stamp differs from its own. The loop stays synchronous and there is still no file-event watcher or async runtime. This changes the loop in ADR 0021; the rest of that ADR stands.
- **Remembered walks:** the terminal board remembers the walk behind a `tests` pattern for 3 seconds, as `devkit serve` does. Files found are still stat'ed on every poll.
- **Skipped folders:** a `**` in a `tests` pattern does not enter `.git`, `.devkit`, `node_modules` or `target`. The folder is skipped by name at any depth. A pattern that spells out its path (`node_modules/**/*.test.ts`) still reads it.

## Alternatives
- Remembered walks alone: cuts the cost to one walk per 3 s, but each walk still freezes the keys for its length.
- Honouring `.gitignore` through the `ignore` crate: more precise than a fixed list, but a new dependency; the list can be replaced by it later.
- The `notify` crate: no idle cost, but rejected for the reasons in ADR 0015, and the three steps above remove the lag without it.

## Consequences
- Keys no longer wait for the change check; changes still show within about a second.
- A test file added or removed shows on the terminal board up to 3 s late; edits to existing files do not.
- Test files under a folder of any of those names, reached through a `**`, are no longer found, including a source folder that happens to be called `target`; the symptom is a requirement with no test naming it. Spell out the folder's path in the pattern to keep them.
- Reloads still run on the key thread, so a key that reloads (a refused write) pays for a walk when the 3 s cache has expired.
- A change made by the board itself is seen twice, once by its own reload and once by the next stamp; the second finds nothing new to show.
