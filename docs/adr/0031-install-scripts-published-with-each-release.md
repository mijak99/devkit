# 0031. Install scripts published with each release
Status: Accepted
Date: 2026-12-26
Specs: INST-001, INST-004, INST-005, INST-006, INST-008, INST-009

## Context
Releases carry a binary archive per platform and a `SHA256SUMS` file. Installing one means choosing the archive, checking it, unpacking it and placing the binary by hand; the alternative is building from source with Rust and a C compiler. A command that pipes a script into a shell runs with the user's rights, so where the script comes from and what it does on failure matter.

A checksum from the same release catches a damaged download. It does not catch a release that someone replaced, since they would replace the checksum too.

## Decision
- Two small hand-written scripts, one for POSIX shells and one for PowerShell, live in this repository and are published as files of every release. The README's commands fetch them from the latest release.
- The checksum check is mandatory and has no switch to skip it.
- The release workflow attests the archives and scripts with GitHub artifact attestations. The scripts do not check these, because that needs the `gh` CLI; the README shows how to.
- They install to `~/.local/bin` on macOS and Linux and to a devkit folder under the user's local application data on Windows.
- On Windows the script adds that folder to the user's `PATH`. On macOS and Linux it prints the line to add, because the right file depends on the shell and is often managed by the user.

## Alternatives
- Fetch the scripts from `main`: an unreleased change to a script reaches users at once, and can disagree with the archives of the latest release.
- cargo-dist, which generates installers: it also generates the release workflow and names the archives, so it would take over the existing workflow.
- Require `gh` to verify attestations: stronger, but the one command would then need another tool installed first.
- Package managers (Homebrew, winget, Scoop): a manifest to maintain in each, and still no single command per platform. They can be added beside the scripts.

## Consequences
- The commands work from the first release that carries the scripts; earlier releases cannot be installed this way.
- A fix to a script reaches users only with a release.
- Trust rests on GitHub and on who can publish releases in this repository. The attestation lets a careful user check more.
- The binaries themselves are not code-signed.
