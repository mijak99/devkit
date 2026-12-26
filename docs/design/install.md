# Installation
Specs: INST

How a released binary gets onto a user's machine. The parts are a POSIX shell script, a PowerShell script and the release workflow that publishes both beside the archives ([ADR 0031](../adr/0031-install-scripts-published-with-each-release.md)). The binary has no part in it: devkit does not update itself or contact the network.

## Flow

```mermaid
flowchart TD
  detect[Detect platform] --> sums[Fetch the release's SHA256SUMS]
  sums --> pick[Find this platform's archive in it]
  pick --> get[Download that archive to a temporary folder]
  get --> verify[Compare checksum]
  verify --> run[Unpack, copy the binary into the install folder under a temporary name and run it]
  run --> swap[Rename it into place]
  swap --> path[Check PATH and report]
```

- **`SHA256SUMS` is the index.** Its line for the platform gives the archive's name, its version and its checksum, so finding the latest release needs no GitHub API call and no rate limit. The archive is then fetched by that version, not as "latest": a release published in between cannot mix two versions.
- **The installed devkit is not touched before the swap.** Every earlier step can fail without a trace, and the temporary files are removed on exit.
- **Half a script does nothing.** The shell script is functions with one call on the last line; the PowerShell script is one block, which does not parse until it is complete.

## The swap

The new binary is copied into the install folder under a temporary name, so that the final step is a rename on one file system. It is run from there too, since programs may not be allowed to run from the system's temporary folder. On macOS and Linux the rename overwrites the old file in one step, and a running devkit keeps its open copy. Windows refuses to overwrite a running program but allows renaming it, so the system's file replacement call moves the old binary aside and the new one in, the script moves the old one back if that stops halfway, and it is deleted once it is free, at the latest by the next install.

## Platforms

The scripts know the platforms the release workflow builds, and a new one is added in both places. An Apple silicon Mac gets the native binary also from a shell running under Rosetta. Windows on ARM gets the x86_64 binary, which Windows 11 emulates; where it does not run, the version check stops the install.

## Testing

The integration tests run the script of the platform they are on against a local server holding a good, damaged or incomplete release, with a temporary home folder. They run a copy whose download address is rewritten: the published scripts deliberately have no setting for another address, since that would also be a way around INST-004. The release workflow runs these tests on every platform before publishing, and after publishing runs the README's commands against the real release.

## Where to look

- `install/`: the scripts
- `crates/devkit-cli/tests/install.rs`
- `.github/workflows/release.yml`
