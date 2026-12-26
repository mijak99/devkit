// ---- planning (WEB-011, docs/design/planning-ux.md) ----

async function fetchPlanning(system) {
  const q = filterQuery();
  q.set("system", system);
  if ($("show-completed").checked) q.set("completed", "1");
  if ($("show-archived").checked) q.set("archived", "1");
  q.set("by", planBy());
  const r = await api("GET", "/api/planning?" + q);
  if (!r.ok) { say(r.data ? r.data.error : "cannot load the planning view"); return null; }
  return r.data;
}

// Planning groups tickets by milestone or by planned release; the choice is kept per browser.
const planBy = () => (remember("devkit.planBy") === "release" ? "release" : "milestone");

async function loadPlanning() {
  const plans = (await Promise.all(state.selected.map(fetchPlanning))).filter(Boolean);
  if (state.view !== "planning") return;
  const many = state.selected.length > 1, by = plans[0]?.by ?? planBy();
  const pick = (value, text) => el("button", { type: "button", "aria-pressed": String(by === value),
    class: by === value ? "current" : "", onclick: () => { remember("devkit.planBy", value);
      loadPlanning(); } }, text);
  paint(
    el("div", { class: "seg lead", role: "group", "aria-label": "Group by" },
      pick("milestone", "Milestones"), pick("release", "Releases")),
    el("p", { class: "muted lead" }, by === "release"
      ? ["Releases are planned here and made on the ", el("a", { href: "#/release" }, "Releases"),
        " page."]
      : ["Milestones are renamed and archived in ", el("a", { href: "#/settings" }, "Settings"),
        "."]),
    ...plans.flatMap((p) => {
      const columns = el("div", { class: "board" }, p.columns.map((c) =>
        milestoneEl(p.system, c, p.by, p.next_version)));
      const add = p.by === "release" ? newRelease(p.system, p.next_version) : newMilestone(p.system);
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

// WEB-011: a milestone becomes a planned release; its tickets without a release join it.
function promoteForm(system, c, next) {
  const version = el("input", { type: "text", "aria-label": "Version of the release",
    placeholder: "e.g. 0.2.0", value: next ?? "", required: true });
  return el("details", { class: "promote" }, el("summary", {}, "Promote to release"),
    el("form", { onsubmit: async (e) => {
      e.preventDefault();
      const r = await api("POST", `/api/milestones/${enc(system)}/${enc(c.id)}/promote`,
        { version: version.value });
      if (!r.ok) return say(r.data ? r.data.error : "the milestone was not promoted");
      remember("devkit.planBy", "release");
      await refresh();
    } }, version, el("button", { type: "submit", class: "primary" }, "Plan release")));
}

// WEB-011: New release plans a release (its version and goal); its notes are written on its page.
// An untouched version follows the one the server offers (REL-021).
const newReleaseDrafts = {};
function newRelease(system, next) {
  const d = newReleaseDrafts[system] ??= { open: false, title: "" };
  const input = (key, label, attrs) => el("input", { type: "text", "aria-label": label, value: d[key] ?? "",
    oninput: (e) => { d[key] = e.target.value; }, ...attrs });
  const version = input("version", "Version of the new release", { placeholder: "e.g. 0.2.0",
    value: d.version ?? next ?? "", required: true });
  const title = input("title", "Goal of the new release", { placeholder: "Goal (optional)" });
  return el("details", { class: "new-milestone", open: d.open,
    ontoggle: (e) => { d.open = e.target.open; } }, el("summary", {}, "New release"),
  el("form", { onsubmit: async (e) => {
    e.preventDefault();
    const r = await api("POST", `/api/plans/${enc(system)}`,
      { version: version.value, title: title.value });
    if (!r.ok) return say(r.data ? r.data.error : "the release was not planned");
    delete newReleaseDrafts[system];
    if (state.view === "release") location.hash = `#/release/${enc(system)}/${enc(r.data.version)}`;
    else await refresh();
  } }, version, title, el("button", { type: "submit", class: "primary" }, "Plan")));
}

// Columns come in the order the server gives: none, active milestones by ID (or planned releases
// by version), then unknown values.
function milestoneEl(system, c, by, next) {
  const release = by === "release";
  const head = c.id
    ? [el("h2", {}, `${c.id}${c.title ? " · " + c.title : ""} `,
      el("span", { class: "count" }, c.tickets.length)),
    el("div", { class: "progress" }, `${c.done} of ${c.total} done`,
      el("progress", { max: c.total || 1, value: c.done })),
    release ? el("div", { class: "all-done" },
      c.total > 0 && c.done === c.total ? el("span", { class: "tag" }, "All done") : null,
      el("a", { href: `#/release/${enc(system)}/${enc(c.id)}` }, "Open"))
      : [c.all_done ? el("div", { class: "all-done" }, el("span", { class: "tag" }, "All done"),
        el("button", { type: "button", onclick: () => closeMilestone(system, c) }, "Close")) : null,
      promoteForm(system, c, next)]]
    : el("h2", {}, c.title, " ", el("span", { class: "count" }, c.tickets.length));
  const col = el("section", { class: "column", "data-milestone": c.key }, head,
    el("ul", { class: "cards" }, c.tickets.map((t) => card(t, true))));
  col.addEventListener("dragover", (e) => { e.preventDefault(); col.classList.add("drop"); });
  col.addEventListener("dragleave", () => col.classList.remove("drop"));
  col.addEventListener("drop", (e) => assign(e, col, system, c.key, by));
  return col;
}

// WEB-011: a drop on another column sets the milestone (or the release) alone, through the same edit
// `task edit --milestone` (`--release`) makes.
async function assign(e, col, system, key, by) {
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
    { version: cur.data.version, edit: by === "release" ? { release: key } : { milestone: key } })
    : cur;
  await refresh();
  if (!r.ok) say(r.data ? r.data.error : "the move failed");
}

// ---- releases (WEB-012) ----

// The section order planning-ux.md fixes; the web test checks it.
const RELEASE_SECTIONS = ["Saved notes", "Release notes", "Create release"];
// The sections of a planned release's page.
const PLAN_SECTIONS = ["Plan", "Review", "Release this plan"];

// What an address without a version shows: the next planned release, else the unreleased changes.
// It stays while it exists, so a new plan does not replace the page.
let releaseChoice = null;

async function loadRelease() {
  const at = state.item, system = at[0] || state.selected[0];
  const releases = api("GET", `/api/release/${enc(system)}`);
  let version = at[1];
  if (!version) {
    const read = await releases;
    const { planned = [], versions = [] } = read.data || {};
    const c = releaseChoice;
    const stays = c && c.at === at && c.system === system && (c.version === "-" ||
      versions.includes(c.version) || planned.some((p) => p.version === c.version));
    version = stays ? c.version : planned[0]?.version || "-";
    // A list that could not be read decides nothing for the next time.
    if (read.ok && !read.data.error) releaseChoice = { at, system, version };
  }
  const [f, rel] = await Promise.all([releases,
    api("GET", `/api/release/${enc(system)}/${enc(version)}`)]);
  if (state.item !== at || system !== (at[0] || state.selected[0])) return;
  if (!f.ok) { paint(); return say(f.data ? f.data.error : "cannot load the release"); }
  const planned = rel.ok && rel.data.plan;
  const out = [el("h1", {}, `${system} ${version === "-" ? "unreleased" : version}${planned ? " (planned)" : ""}`),
    releaseForm(f.data, version)];
  // After a release is made, its page says so and how to publish it, until another is opened.
  if (state.created && (state.created.version !== version || state.created.system !== system)) {
    state.created = null; }
  if (state.created) out.push(createdNotice(state.created));
  if (!rel.ok) say(rel.data ? rel.data.error : "cannot load the release");
  if (rel.ok) out.push(...(planned ? planBody(rel.data.plan) : releaseBody(rel.data)));
  if (version === "-" && f.data.composites.length) out.push(compositeList(f.data.composites));
  paint(el("div", { class: "page release" }, out));
}

// REL-006: the composite release files as written; nothing in them is checked.
function compositeList(composites) {
  return el("section", { "aria-label": "Composite releases" }, el("h2", {}, "Composite releases"),
    composites.map((c) => [el("h3", {}, c.name, " ", el("span", { class: "muted" }, c.path || "")),
      c.error ? el("p", { class: "error" }, c.error) : el("ul", {}, c.entries.map((e) => {
        const name = `${e.system} ${e.version}`;
        const href = `#/release/${enc(e.system)}/${enc(e.version)}`;
        return el("li", {}, e.made ? el("a", { href }, name) : name,
          e.tag ? el("span", { class: "muted" }, ` tag ${e.tag}`) : null);
      }))]));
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
  f.planned.map((p) => el("option", { value: p.version, selected: p.version === version },
    `${p.version} (planned)`)),
  f.versions.map((v) => el("option", { value: v, selected: v === version }, v)));
  return el("div", {}, el("form", { onsubmit: (e) => e.preventDefault() }, sys,
    el("label", {}, "Version ", ver)), newRelease(f.system, f.next_version));
}

function createdNotice(c) {
  return el("div", { class: "notice", role: "status" },
    el("p", {}, `Created tag ${c.tag} on ${c.commit}. Nothing is pushed: git push <remote> ${c.tag}`),
    c.cleared && c.cleared.length ? el("p", {},
      `Unfinished tickets lost their release: ${c.cleared.join(", ")}.`) : null,
    c.added && c.added.length ? el("p", {},
      `Shipped tickets in no release got ${c.version}: ${c.added.join(", ")}.`) : null,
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
  el("p", { class: "muted" }, "Shipped tickets in no release get this one. Nothing is pushed."),
  el("button", { type: "submit", class: "primary" }, "Create release"));
}

// What was typed on a planned release's page survives a refresh; untouched fields follow the
// repository.
let planDraft = null;

// WEB-012: a planned release: edit it, review it against the commits, release it.
function planBody(p) {
  if (!planDraft || planDraft.system !== p.system || planDraft.version !== p.version) {
    planDraft = { system: p.system, version: p.version };
  }
  const d = planDraft;
  const field = (key, label, value) => el("input", { type: "text", "aria-label": label, value,
    oninput: (e) => { d[key] = e.target.value; } });
  const version = field("rename", "Version", d.rename ?? p.version);
  const title = field("title", "Goal", d.title ?? p.title ?? "");
  const notes = el("textarea", { rows: 12, "aria-label": "Notes",
    oninput: (e) => { d.notes = e.target.value; } }, d.notes ?? p.notes);
  const save = async () => {
    const edit = { title: title.value, notes: notes.value };
    if (version.value.trim() !== p.version) edit.rename = version.value;
    const r = await api("PUT", `/api/plans/${enc(p.system)}/${enc(p.version)}`, edit);
    if (!r.ok) return say(r.data ? r.data.error : "the plan was not saved");
    planDraft = null;
    if (r.data.version !== p.version) location.hash = `#/release/${enc(p.system)}/${enc(r.data.version)}`;
    else await refresh();
  };
  const release = async () => {
    // The saved version, with the notes as typed; without notes the generated ones.
    const res = await api("POST", `/api/release/${enc(p.system)}`,
      { version: p.version, notes: notes.value.trim() || p.generated });
    if (!res.ok) return say(res.data ? res.data.error : "the release was not created");
    planDraft = null;
    state.created = res.data;
    location.hash = `#/release/${enc(p.system)}/${enc(res.data.version)}`;
  };
  const list = (title, l, note) => l.length ? [el("h3", {}, title), note ? el("p", { class: "muted" }, note) : null,
    el("ul", {}, l.map((t) => el("li", {}, el("a", { href: itemHref(t) },
      el("span", { class: "id" }, label(t.system, t.id)), " ", t.title),
      t.status ? ` [${t.status}]` : "", t.release && t.release !== p.version ? ` (release ${t.release})` : "")))] : null;
  const review = [
    ...p.warnings.map((w) => el("p", { class: "error" }, w)),
    list("Ready", p.ready), list("Not finished", p.unfinished),
    list("Not planned", p.not_planned, "Named by commits since the latest release; in no release."),
    list("Done, no commits since the latest release", p.no_commits,
      "These may have shipped earlier."),
    !p.ready.length && !p.unfinished.length ?
      el("p", { class: "muted" }, "No ticket is planned in this release yet: put tickets in it from Planning.") : null,
  ];
  const body = {
    "Plan": el("form", { class: "create", onsubmit: (e) => { e.preventDefault(); save(); } },
      el("label", {}, "Version ", version), el("label", {}, "Goal ", title),
      el("label", {}, "Draft notes, saved in the plan and used as the tag's message", notes),
      el("button", { type: "submit", class: "primary" }, "Save plan")),
    "Review": review,
    "Release this plan": [el("p", { class: "muted" },
      `Tags HEAD as ${p.tag} with the notes above (the generated ones when there are none). ` +
      "Planned tickets that are not done lose their release; done ones listed as not planned get it. " +
      "Nothing is pushed."),
    el("button", { type: "button", class: "primary", onclick: release }, `Release ${p.version}`)],
  };
  return PLAN_SECTIONS.map((s) => el("section", { "aria-label": s }, el("h2", {}, s), body[s]));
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
