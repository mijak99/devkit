# Commits
Specs: GIT-001, GIT-002, GIT-003, GIT-004, GIT-005

How devkit reads references from commit messages, which carry them mainly as git trailers ([ADR 0003](../adr/0003-commit-refs-as-trailers.md)), adds history to the graph, and checks messages before they are committed.

## References in a message

`git::message_refs` reads each `Task:`, `Req:` and `ADR:` line (keys in any case, values comma-separated) and each `[REF]` in the subject. Subject items that do not look like `CODE-12` or `system:CODE-12`, such as `[skip ci]`, are not references.

`commits::references(workspace, message, changed files)` resolves each one:

- `system:ID` resolves in the named system.
- `ID` resolves in the one system owning the changed files, or in the only system when the commit changes no system's files. A commit spanning systems gets a problem for each unqualified reference; it still gets its target when exactly one of those systems has the ID, so history stays readable.
- An ID a ticket was renumbered from (a `Renumbered: OLD -> NEW` line in its notes) resolves to that ticket.

Each reference carries its targets and, when it is not acceptable, a problem saying why. `check --since` (CHECK-008) and the hook report the same problems; CHECK-008 also requires a ticket, through a `Task:` trailer or a subject item naming a ticket.

## History in the graph

`Workspace::add_history` reads every non-merge commit with its changed files in one `git log`, and adds:

- a `Kind::Commit` item per commit: ID the 7-character hash, title the subject, system the one owning its changed files or none;
- an `implements` relation from the commit to each reference's targets, or to `End::Missing` for a reference naming nothing;
- a `changes` relation from each ticket the commit names to each document whose text it changes, once per ticket and document. An ADR or design document counts as a whole. In a spec file, the commit's changed line ranges are mapped to the requirement headings of the file as committed, so only the requirements whose sections changed are linked. `git::file_changes` reads the ranges and the texts for all commits at once, with one `git diff-tree --stdin` per hundred spec files and one `git cat-file --batch`, so the number of git processes does not grow with the history. When git cannot read one of them (an object a partial clone cannot fetch), it asks for each by itself and leaves out those that fail.

Relations from history are declared at `commit <hash>` and are not CHECK-002 findings: history cannot be corrected, and CHECK-008 covers new commits. Opening a workspace does not read history; `trace` and `matrix` add it.

## The commit-msg hook

`devkit hook install` writes `commit-msg` into the folder `git rev-parse --git-path hooks` names, as a `sh` script that runs this binary by its absolute path: `devkit hook commit-msg "$1"`. A `commit-msg` hook without devkit's marker line is left alone, with a message saying which line to add to it.

`devkit hook commit-msg <file>` drops comment lines and anything after `commit -v`'s scissors line, takes the staged files from `git diff --cached --name-only`, and refuses the commit (exit 1) when any reference has a problem. A message without references is accepted; requiring a ticket is CHECK-008's job.

## Where to look

- `crates/devkit-core/src/commits.rs`, `git.rs`, `workspace/history.rs` (`add_history`, `changed_documents`); `crates/devkit-cli/src/maintain.rs` (`commit_msg`, `install_hook`)
- `crates/devkit-core/tests/commits.rs`; `crates/devkit-cli/tests/cli.rs` (`commit_msg_hook`)
