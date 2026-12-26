---
capability: Installation
code: INST
---
# Installation

Purpose: get a released devkit onto a machine with one command, without a Rust toolchain and without putting an existing installation at risk.

## Requirements

### INST-001: One command
Status: approved
One command in a POSIX shell on macOS and Linux, and one in PowerShell on Windows, SHALL install the latest published release's binary for the machine's operating system and processor.

### INST-002: Chosen version
Status: approved
The user SHALL be able to name the version to install. A version that has no published binaries SHALL install nothing and be reported.

### INST-003: Unsupported platform
Status: approved
On an operating system or processor without a published binary, the installer SHALL change nothing, exit non-zero and point to building from source.

### INST-004: Verified download
Status: approved
The installer SHALL download only over HTTPS from devkit's GitHub repository, and SHALL check the archive against the release's published SHA-256 checksum before unpacking it. When the checksum differs, is missing or cannot be computed, it SHALL install nothing and exit non-zero.

#### Scenario: Damaged archive
- GIVEN devkit is installed and the downloaded archive does not match its checksum
- WHEN the installer runs
- THEN it exits non-zero and names the checksum as the reason
- AND the installed devkit is unchanged

### INST-005: No elevated rights
Status: approved
The installer SHALL install for the current user only, SHALL NOT ask for or need administrator rights, and SHALL print the path and version of the installed binary.

### INST-006: Existing installation is safe
Status: approved
The installer SHALL replace an installed devkit only with a complete binary that has run and reported the expected version on this machine. A run that fails or is interrupted before that, including one whose script arrived only in part, SHALL leave the installed devkit working.

#### Scenario: Partly downloaded script
- GIVEN the connection breaks while the script is downloading
- WHEN the shell runs the part that arrived
- THEN nothing is installed or changed

### INST-007: Upgrade
Status: approved
Running the installer with devkit already installed SHALL replace it with the requested release, also while the installed devkit is running.

### INST-008: Reachable on PATH
Status: approved
When the install folder is not on the user's `PATH`, the installer SHALL add it for the user and say so on Windows, and SHALL print how to add it on macOS and Linux, where it SHALL NOT edit shell configuration. When another devkit comes first on the `PATH`, it SHALL name that file.

### INST-009: Provenance
Status: approved
Each published archive and install script SHALL carry a signed attestation that this repository's release workflow built it, which a user can verify independently of the installer.
