# Planning: UX
Specs: WEB-009, WEB-011, WEB-012, WEB-020

What a person sees and does in the web UI's planning view: milestones with their tickets and progress, and releases with what they shipped. The rest of the UI (rail, filters, ticket reader, settings) is in [web-ux.md](web-ux.md) and [web-workspace-ux.md](web-workspace-ux.md); the server side in [web.md](web.md).

## Getting there

**Planning** in the rail, after **Board**, opens `#/planning`. A release opens at `#/release/<system>/<version>`; with `-` as the version, the unreleased changes; without one, the planned release with the lowest version, or the unreleased changes when none is planned. Back, Forward, reload and bookmarks work as for the other views.

## Milestones

- The view follows the system filter as the board does: one system gives one row of columns, several give a lane per system headed by its name. Cards move only within their own lane.
- Columns, left to right: **No milestone**, then each active milestone in ID order (`m-0`, `m-1`, …), then one column per milestone value that names no active milestone (a typo, a value that names nothing), headed by the value as written, so nothing disappears. A value that names a closed milestone is the exception (see below).
- A ticket is in a milestone's column when its `milestone` is the milestone's ID or title, ignoring case.
- A milestone's column is headed by its ID and title, and below them its progress: `3 of 8 done` and a bar. Done means the system's last configured status (the board's rightmost column). The count covers the milestone's active and completed tickets whatever the filters and toggles show; archived tickets do not count.
- Cards are the board's cards plus the ticket's status. Within a column they are ordered by status in board order, then as the board orders them, so finished work sinks to the bottom.
- The ticket filters and **Show completed** / **Show archived** apply to the cards as on the board. With a filter set, a column's card count shows the shown cards; the progress line does not change.
- **Milestones** and **Releases** above the columns choose what the columns are; the choice is kept per browser. By release, the columns are **No release**, then each planned release (not made yet) by version, lowest first, headed by its version and goal with its progress and an **Open** link to its page, then one column per release value that names no planned or made release, as written. A release that is made has no column. A drop sets `release`; a refusal puts the card back with the reason. **New release** (version, filled with the next one to plan (REL-021), and an optional goal) plans a release; an emptied version field shows `e.g. 0.2.0`. By release there is no Close; **Promote to release** on a milestone column asks for a version, filled the same way, and plans the release from the milestone, then shows the release columns.
- A line above the columns says that milestones are renamed and archived in Settings, linking there. Above each system's columns, **New milestone** opens a one-field form for the title, which keeps its text and open state when the page refreshes; **Add** creates the milestone as Settings does, with the next free ID.
- A milestone with at least one active or completed ticket and all of them in the last status shows **All done** under its progress, with a **Close** button. Closing asks first (it moves the milestone file to the archive; its tickets keep their `milestone` value) and is refused with the reason if an unfinished ticket names the milestone, which cannot happen from the button. A milestone with unfinished tickets has no Close: move those tickets to another milestone or clear them first, or archive an empty milestone in Settings.
- A closed milestone has no column, and neither do the tickets that still name it, so a closed milestone's work leaves the view. **Show archived** brings them back as the columns of unknown values, headed by the value as written.

## Assigning and moving

- Dragging a card to another column sets its milestone to that column's milestone ID, or clears it on **No milestone**. Nothing else in the file changes but its updated date, as with `task edit`. Dropping a card in its own column does nothing: order within a milestone is not stored.
- A card dropped on a column of an unknown milestone value takes that value as written.
- Keyboard and touch: clicking a card or pressing Enter opens the ticket reader, whose **Milestone** field does the same.
- A move is saved at once. If it is refused (the file changed, or a write failed) the card returns to where it was and the message is shown.

## Releases

- The release view is headed by the system and either **Unreleased** or the version, and the range as the CLI states it: `From v0.1.0 to v0.2.0, 14 commits.`, or `From v0.2.0 to HEAD, 3 commits.` for the unreleased changes, which also show the suggested version.
- A form above it holds **System** (with several systems) and **Version**: **Unreleased** first, then the system's releases newest first; choosing one opens it. **Releases** in the rail opens the planned release with the lowest version, or **Unreleased** when none is planned; that choice stays while the page is open. A system without a `tag` pattern shows the reason instead of the form.
- Below, **Release notes**: shipped tickets grouped under their class label (`feat`, `fix`, …, `other`), each with the requirements it added or changed, then **Partly included** (the named tickets that are not done, left out when there are none), then **Commits without a ticket**, as `release notes` lists them. A release whose tag has a message shows it first as **Saved notes**.
- Every ticket and requirement links to its item page; a commit links to its commit page.
- The view refreshes when files change, like the other views. A new tag shows on reload.
- For the unreleased changes, when there are some, a last section **Create release** holds a form: **Version**, filled with the suggested version (empty when there is none), and **Notes, saved as the tag's message**, filled with the generated notes, a line saying that shipped tickets in no release get this one, and **Create release**. What was typed stays when the page refreshes (not the cursor position); fields left alone follow the repository, and a draft is dropped when another address is opened. A refusal is shown as a message with the reason and nothing is lost. On success the page opens the new release, where a notice says the tag was created on which commit, that nothing is pushed, and gives `git push <remote> <tag>`, followed by the tickets that lost their release, the shipped ones that got it, and any warning (uncommitted changes).

- Last on the unreleased page, when the system has any, **Composite releases**: a heading per `releases/<name>.toml` with the file's path, then its `system version` lines, each with its tag dimmed and, when that release is made, a link to its page. The files are written by hand; the page only shows them.
- **Releases** lists, besides Unreleased and the made releases, the planned ones, each marked **(planned)**, and **New release** under the version choice (version, optional goal) opens the new plan's page.
- A planned release's page is headed by the system and the version with **(planned)**, and has three sections in this order. **Plan**: **Version**, **Goal** and the draft notes, with **Save plan**; changing the version renames the plan and the tickets in it. **Review**: warnings, then the **Ready**, **Not finished**, **Not planned** and **Done, no commits since the latest release** lists, each ticket linking to its page with its status, or a line saying that no ticket is planned yet. **Release this plan**: what it will do (tag, the notes above or the generated ones when there are none, planned tickets that are not done lose their release, done ones listed as not planned get it, nothing is pushed) and the **Release** button. What was typed stays when the page refreshes and is dropped when another address is opened. After releasing, the made release opens with the notice, which also names the tickets that lost their release and those that got it.
