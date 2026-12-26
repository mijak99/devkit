# 0032. Ticket and ADR numbers are allocated above every branch
Status: Accepted
Date: 2026-12-26
Specs: IDS-001, IDS-003
Supersedes: 0012

## Context
Allocation read the working tree only (ADR 0012), so two branches could hand out the same number. With several contributors that becomes common. Once both branches are merged, references to the shared number cannot be told apart, and `renumber` leaves them to the user. Renumbering before the merge avoids that, but only if the new number is free on the other branches too.

## Decision
In a Git repository, the next ticket or ADR number is one above the highest in the working tree and in the names of files ever added on a local or remote-tracking branch. One `git log` over the item folders reads them. Nothing is fetched. Outside a repository, the files alone decide. If Git fails inside a repository, allocation fails and nothing is written.

Requirement IDs are still allocated from the files: they are headings inside spec files, not file names.

There is no setting. Backlog.md's `check_active_branches` is about showing ticket states from other branches, which devkit does not do.

## Alternatives
- The tips of all branches, with `git ls-tree` per branch: about 27 ms per branch on Windows, so some 13 s with 500 branches. The `git log` took 0.3 s with 500 branches and 20,500 commits.
- The tips through `git cat-file --batch`: 1.7 s for the same repository, and devkit would have to parse Git's tree format.
- Random IDs, or a prefix per person: no collisions, but IDs that are harder to read or need administration.
- A committed counter, or a server that gives out numbers: a merge conflict of its own, or no offline use.

## Consequences
- A number that was committed is not handed out again after its file is deleted, so old commit trailers keep their meaning. A number far too high, once committed, also stays used.
- Two people who allocate before one has pushed and the other fetched still collide. `check` finds it (CHECK-003) and `renumber` repairs it, best on the branch before merging.
- The time grows with the length of the history, not with the number of branches.
- A backlog or ADR folder that is a Git submodule is read from its files only: its history is not in the repository's.
- Git matches folder names by case. On Windows and macOS, a location written in another case than the committed folder finds the files but not the other branches' numbers.
- In a clone without tree objects (`--filter=tree:0`) allocation fails instead of fetching them.
