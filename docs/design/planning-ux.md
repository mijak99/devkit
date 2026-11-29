# Planning: UX
Specs: WEB-011, WEB-012

What a person sees and does in the web UI's planning view: milestones with their tickets and progress, and releases with what was planned against what shipped. The rest of the UI (rail, filters, ticket reader, settings) is in [web-ux.md](web-ux.md) and [web-workspace-ux.md](web-workspace-ux.md); the server side in [web.md](web.md).

## Getting there

**Planning** in the rail, after **Board**, opens `#/planning`. A release opens at `#/release/<system>/<version>`, with `?milestone=<id>` when the planned tickets come from a milestone not named after the version. Back, Forward, reload and bookmarks work as for the other views.

## Milestones

- The view follows the system filter as the board does: one system gives one row of columns, several give a lane per system headed by its name. Cards move only within their own lane.
- Columns, left to right: **No milestone**, then each active milestone in ID order (`m-0`, `m-1`, …), then one column per milestone value that names no active milestone (an archived milestone, a typo), headed by the value as written, so nothing disappears.
- A ticket is in a milestone's column when its `milestone` is the milestone's ID or title, ignoring case, as `release` reads it.
- A milestone's column is headed by its ID and title, and below them its progress: `3 of 8 done` and a bar. Done means the system's last configured status (the board's rightmost column). The count covers the milestone's active and completed tickets whatever the filters and toggles show; archived tickets do not count.
- Cards are the board's cards plus the ticket's status. Within a column they are ordered by status in board order, then as the board orders them, so finished work sinks to the bottom.
- The ticket filters and **Show completed** / **Show archived** apply to the cards as on the board. With a filter set, a column's card count shows the shown cards; the progress line does not change.
- Each milestone column has a **Release view** link (not **Release**, which would read as an action) to its release view (below), with the milestone's title as the version and its ID as the milestone.
- A line above the columns says that milestones are added, renamed and archived in Settings, linking there, and has a **Releases** link opening the release form for the first selected system.

## Assigning and moving

- Dragging a card to another column sets its milestone to that column's milestone ID, or clears it on **No milestone**. Nothing else in the file changes but its updated date, as with `task edit`. Dropping a card in its own column does nothing: order within a milestone is not stored.
- A card dropped on a column of an unknown milestone value takes that value as written.
- Keyboard and touch: clicking a card or pressing Enter opens the ticket reader, whose **Milestone** field does the same.
- A move is saved at once. If it is refused (the file changed, or a write failed) the card returns to where it was and the message is shown.

## Releases

- The release view is headed by the system and version, and the range as the CLI states it: `From v0.1.0 to v0.2.0, 14 commits.`, or `to HEAD (no tag v0.2.0 yet)`.
- A form above it holds **System** (with several systems), **Version** with the system's existing release versions offered newest first, and **Milestone** (**Named after the version**, or one of the system's milestones). **Show** opens the release. A system without a `tag` pattern shows the reason instead of the form.
- Below, in this order:
  1. **Planned, not shipped** and **Shipped, not planned**, as `release diff` lists them, each list saying `(none)` when empty.
  2. **Release notes**: shipped tickets grouped under their class label (`feat`, `fix`, …, `other`), each with the requirements it added or changed, then **Partly included** (the named tickets that are not done, left out when there are none), then **Commits without a ticket**, as `release notes` lists them.
  3. **Planned**: every planned ticket with its status.
- Every ticket and requirement links to its item page; a commit links to its commit page.
- The view refreshes when files change, like the other views. A new tag shows on reload.

## Out of scope

Composite releases (`release show`, REL-006) are not shown here. Creating tags is left to git.
