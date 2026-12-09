// ---- planning (WEB-011, docs/design/planning-ux.md) ----

async function fetchPlanning(system) {
  const q = filterQuery();
  q.set("system", system);
  if ($("show-completed").checked) q.set("completed", "1");
  if ($("show-archived").checked) q.set("archived", "1");
  const r = await api("GET", "/api/planning?" + q);
  if (!r.ok) { say(r.data ? r.data.error : "cannot load the planning view"); return null; }
  return r.data;
}

async function loadPlanning() {
  const plans = (await Promise.all(state.selected.map(fetchPlanning))).filter(Boolean);
  if (state.view !== "planning") return;
  const many = state.selected.length > 1;
  paint(
    el("p", { class: "muted lead" }, "Milestones are renamed and archived in ",
      el("a", { href: "#/settings" }, "Settings"),
      "."),
    ...plans.flatMap((p) => {
      const columns = el("div", { class: "board" }, p.columns.map((c) => milestoneEl(p.system, c)));
      const add = newMilestone(p.system);
      return many ? el("section", { class: "lane", "aria-label": p.system }, el("h2", {}, p.system),
        add, columns) : [add, columns];
    }));
  reopen();
}

// WEB-011: New milestone adds an active milestone with the next ID.
// What was typed in New milestone survives a refresh, like the release form's.
const milestoneDraft = {};
function newMilestone(system) {
  const d = milestoneDraft[system] ??= { open: false, title: "" };
  const title = el("input", { type: "text", "aria-label": "Milestone title", required: true,
    value: d.title, oninput: (e) => { d.title = e.target.value; } });
  return el("details", { class: "new-milestone", open: d.open,
    ontoggle: (e) => { d.open = e.target.open; } }, el("summary", {}, "New milestone"),
  el("form", { onsubmit: async (e) => {
    e.preventDefault();
    const r = await api("POST", `/api/milestones/${enc(system)}`, { title: title.value });
    if (!r.ok) return say(r.data ? r.data.error : "the milestone was not added");
    delete milestoneDraft[system];
    await refresh();
  } }, title, el("button", { type: "submit", class: "primary" }, "Add")));
}

// WEB-011: Close moves a finished milestone to the archive; its tickets keep their value.
async function closeMilestone(system, c) {
  if (!confirm(`Close ${c.id} · ${c.title}? Its tickets keep their milestone value.`)) return;
  const r = await api("POST", `/api/milestones/${enc(system)}/${enc(c.id)}/close`, {});
  await refresh();
  if (!r.ok) say(r.data ? r.data.error : "the milestone was not closed");
}

// Columns come in the order the server gives: no milestone, active milestones by ID, then unknown
// values.
function milestoneEl(system, c) {
  const head = c.id
    ? [el("h2", {}, `${c.id} · ${c.title} `, el("span", { class: "count" }, c.tickets.length)),
      el("div", { class: "progress" }, `${c.done} of ${c.total} done`,
        el("progress", { max: c.total || 1, value: c.done })),
      c.all_done ? el("div", { class: "all-done" }, el("span", { class: "tag" }, "All done"),
        el("button", { type: "button", onclick: () => closeMilestone(system, c) }, "Close")) : null]
    : el("h2", {}, c.title, " ", el("span", { class: "count" }, c.tickets.length));
  const col = el("section", { class: "column", "data-milestone": c.key }, head,
    el("ul", { class: "cards" }, c.tickets.map((t) => card(t, true))));
  col.addEventListener("dragover", (e) => { e.preventDefault(); col.classList.add("drop"); });
  col.addEventListener("dragleave", () => col.classList.remove("drop"));
  col.addEventListener("drop", (e) => assign(e, col, system, c.key));
  return col;
}

// WEB-011: a drop on another column sets the milestone alone, through the same edit `task edit
// --milestone` makes.
async function assign(e, col, system, milestone) {
  e.preventDefault();
  col.classList.remove("drop");
  let from;
  try { from = JSON.parse(e.dataTransfer.getData("text/plain")); } catch { return; }
  const [sys, id] = from;
  if (sys !== system) return say(
    `${label(sys, id)} belongs to ${sys}; cards move only within their own system's lane.`);
  if ([...col.querySelectorAll(".card")].some((c) => c.dataset.id === id)) return;
    // order within a milestone is not stored
  const path = `/api/tickets/${enc(system)}/${enc(id)}`;
  const cur = await api("GET", path);
  const r = cur.ok ? await api("PUT", path,
    { version: cur.data.version, edit: { milestone } }) : cur;
  await refresh();
  if (!r.ok) say(r.data ? r.data.error : "the move failed");
}

// ---- releases (WEB-012) ----

// The section order planning-ux.md fixes; the web test checks it.
const RELEASE_SECTIONS = ["Saved notes", "Release notes", "Create release"];

async function loadRelease() {
  const system = state.item[0] || state.selected[0], version = state.item[1] || "-";
  const [f, rel] = await Promise.all([
    api("GET", `/api/release/${enc(system)}`),
    api("GET", `/api/release/${enc(system)}/${enc(version)}`)]);
  if (state.view !== "release") return;
  if (!f.ok) { paint(); return say(f.data ? f.data.error : "cannot load the release"); }
  const out = [el("h1", {}, `${system} ${version === "-" ? "unreleased" : version}`),
    releaseForm(f.data, version)];
  // After a release is made, its page says so and how to publish it, until another is opened.
  if (state.created && (state.created.version !== version || state.created.system !== system)) {
    state.created = null; }
  if (state.created) out.push(createdNotice(state.created));
  if (!rel.ok) say(rel.data ? rel.data.error : "cannot load the release");
  if (rel.ok) out.push(...releaseBody(rel.data));
  paint(el("div", { class: "page release" }, out));
}

function releaseForm(f, version) {
  if (f.error) return el("p", { class: "error" }, f.error);
  const sys = state.systems.length > 1
    ? el("label", {}, "System ",
      el("select", { onchange: (e) => { location.hash = `#/release/${enc(e.target.value)}`; } },
      state.systems.map((s) => el("option", { value: s, selected: s === f.system }, s))))
    : null;
  const ver = el("select", { "aria-label": "Version",
    onchange: (e) => { location.hash = `#/release/${enc(f.system)}/${enc(e.target.value)}`; } },
  el("option", { value: "-", selected: version === "-" }, "Unreleased"),
  f.versions.map((v) => el("option", { value: v, selected: v === version }, v)));
  return el("form", { onsubmit: (e) => e.preventDefault() }, sys, el("label", {}, "Version ", ver));
}

function createdNotice(c) {
  return el("div", { class: "notice", role: "status" },
    el("p", {}, `Created tag ${c.tag} on ${c.commit}. Nothing is pushed: git push <remote> ${c.tag}`),
    c.warnings.map((w) => el("p", { class: "error" }, w)));
}

// What was typed in the create form survives a refresh; untouched fields follow the server.
let releaseDraft = null;
function createForm(r) {
  if (!releaseDraft || releaseDraft.system !== r.system) releaseDraft = { system: r.system };
  const d = releaseDraft;
  const version = el("input", { type: "text", "aria-label": "New version", required: true,
    value: d.version ?? r.suggested_version ?? "", oninput: (e) => { d.version = e.target.value; } });
  const notes = el("textarea", { rows: 14, "aria-label": "Notes",
    oninput: (e) => { d.notes = e.target.value; } }, d.notes ?? r.generated);
  return el("form", { class: "create", onsubmit: async (e) => {
    e.preventDefault();
    const res = await api("POST", `/api/release/${enc(r.system)}`,
      { version: version.value, notes: notes.value });
    if (!res.ok) return say(res.data ? res.data.error : "the release was not created");
    releaseDraft = null;
    state.created = res.data;
    location.hash = `#/release/${enc(r.system)}/${enc(res.data.version)}`;
  } },
  el("label", {}, "Version ", version),
  el("label", {}, "Notes, saved as the tag's message", notes),
  el("button", { type: "submit", class: "primary" }, "Create release"));
}

// As `release notes` lists them.
function releaseBody(r) {
  const link = (o) => el("a", { href: itemHref(o) },
    el("span", { class: "id" }, label(o.system, o.id)), " ", o.title);
  const entries = (title, list) => [el("h3", {}, title), el("ul", {}, list.map((t) =>
    el("li", {}, link(t.ticket), t.requirements.length ?
      [" (", t.requirements.flatMap((q, i) =>
        [i ? ", " : null, el("a", { href: itemHref(q) }, q.id)]), ")"] : null)))];
  const loose = r.commits.filter((c) => !c.tickets.length);
  const notes = [
    ...r.groups.map((g) => entries(g.label, g.tickets)),
    r.partly_included.length ? entries("Partly included", r.partly_included) : null,
    loose.length ? [el("h3", {}, "Commits without a ticket"), el("ul", {}, loose.map((c) =>
      el("li", {}, el("a", { href: itemHref({ system: "", kind: "commit", id: c.hash }) }, c.hash),
        " ", c.subject)))] : null,
    !r.groups.length && !r.partly_included.length && !loose.length ?
      el("p", { class: "muted" }, "(none)") : null,
  ];
  const body = { "Saved notes": r.message ? el("pre", {}, r.message) : null, "Release notes": notes,
    "Create release": r.generated != null && r.commits.length ? createForm(r) : null };
  const end = r.tag || "HEAD";
  return [el("p", { class: "muted" },
    `From ${r.previous || "the first commit"} to ${end}, ${r.commits.length} commits.`,
    r.suggested_version ? ` Suggested version: ${r.suggested_version}.` : ""),
  ...RELEASE_SECTIONS.filter((s) => body[s]).map((s) =>
    el("section", { "aria-label": s }, el("h2", {}, s), body[s]))];
}
