# UX design docs (`<feature>-ux.md`)

A `-ux.md` doc is written before the feature is built, using the project's UX/design-system skill if it has one, and is a Gate B stop in `flow-deliver`. Write it in the present tense, as the built feature, not as a proposal ("the column shows", not "we will add a column"). Keep it current after the build like any other design doc.

A feature that adds to an existing screen re-checks the **whole screen** it lands on against the project's UX skill (length, order, budgets), not only its own section: screens grow one reasonable section at a time, and no single section shows the overflow. The `-ux.md` mock shows the whole screen.

The same holds across screens: the tap count is measured from where the user starts the flow (the screen they land on), not from the screen being designed. A headline capability in the project overview is reachable in 2 taps or fewer.

A `-ux.md` covers waiting as well as layout. Its state table has **loading** and **refreshing** rows: refreshing keeps the content on screen and marks it as updating, never swaps it for a spinner, and what the previous screen already had (name, status, thumbnail) shows at once. List the requests the screen waits on before it is usable, and mark the ones that wait on another.

A `-ux.md` doc describes what the user sees and does; it is not a component. Link it from the subsystem doc it belongs to, never from `architecture.md`. If no subsystem doc fits, write a short one first. Data flow, contracts and storage go in the subsystem doc, not the `-ux.md`.