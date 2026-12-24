# 0028. A release claims the unplanned tickets it ships
Status: Accepted
Date: 2026-12-24
Specs: REL-011, REL-019, WEB-012
Amends: 0026

## Context
[ADR 0026](0026-planned-releases.md) gives a ticket its `release` when it is planned, and making a release only took the value away from planned tickets that were not done. A ticket that shipped without being planned kept no `release`, so the planning view went on offering finished, shipped work under **No release**.

## Decision
- Making a release sets `release: <version>` on the done tickets its commits name that are in no release. It happens with or without a plan, after the tag, in the same commit that clears the unfinished tickets.
- Tickets that name another release keep it; tickets that are not done, archived tickets and other systems' tickets are left alone.
- The rest of ADR 0026 stands: `release` is normally set when a ticket is planned, and what a release shipped is derived from commits and tags.

## Alternatives
- Derive in the planning view which tickets have shipped: nothing to write, but every load would read the commits of all releases, which grows with the repository.
- Leave it to the person, who sees these tickets as **Not planned** in the plan's review: easily missed, and there is no review without a plan.

## Consequences
- The planning view needs only the ticket files and the tags to leave out shipped work.
- A release without a plan can also write and commit ticket files after the tag.
- A done ticket's `release` no longer always means it was planned there: it was planned for that release or shipped in it unplanned.
- Tickets shipped by a tag made by hand get no `release`.
