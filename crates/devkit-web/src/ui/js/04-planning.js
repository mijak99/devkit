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
    el("p", { class: "muted lead" }, "Milestones are added, renamed and archived in ",
      el("a", { href: "#/settings" }, "Settings"),
      ". ", el("a", { href: `#/release/${enc(state.selected[0])}` }, "Releases")),
    ...plans.map((p) => {
      const columns = el("div", { class: "board" }, p.columns.map((c) => milestoneEl(p.system, c)));
      return many ? el("section", { class: "lane", "aria-label": p.system }, el("h2", {}, p.system),
        columns) : columns;
    }));
  reopen();
}

// Columns come in the order the server gives: no milestone, active milestones by ID, then unknown
// values.
function milestoneEl(system, c) {
  const head = c.id
    ? [el("h2", {}, `${c.id} · ${c.title} `, el("span", { class: "count" }, c.tickets.length)),
      el("div", { class: "progress" }, `${c.done} of ${c.total} done`,
        el("progress", { max: c.total || 1, value: c.done })),
      el("a", {
        href: `#/release/${enc(system)}/${enc(c.title)}?milestone=${enc(c.id)}` }, "Release view")]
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
const RELEASE_SECTIONS = ["Planned, not shipped", "Shipped, not planned", "Release notes", "Planned"];

async function loadRelease() {
  const system = state.item[0] || state.selected[0], version = state.item[1];
  const milestone = state.query.get("milestone") || "";
  const [f, rel] = await Promise.all([
    api("GET", `/api/release/${enc(system)}`),
    version ?
      api("GET", `/api/release/${enc(system)}/${enc(version)}?milestone=${enc(milestone)}`)
      : null]);
  if (state.view !== "release") return;
  if (!f.ok) { paint(); return say(f.data ? f.data.error : "cannot load the release"); }
  const out = [el("h1", {}, version ? `${system} ${version}` : `${system} releases`),
    releaseForm(f.data, version, milestone)];
  if (rel && !rel.ok) say(rel.data ? rel.data.error : "cannot load the release");
  if (rel && rel.ok) out.push(...releaseBody(rel.data));
  paint(el("div", { class: "page release" }, out));
}

function releaseForm(f, version, milestone) {
  if (f.error) return el("p", { class: "error" }, f.error);
  const sys = state.systems.length > 1
    ? el("label", {}, "System ",
      el("select", { onchange: (e) => { location.hash = `#/release/${enc(e.target.value)}`; } },
      state.systems.map((s) => el("option", { value: s, selected: s === f.system }, s))))
    : null;
  const ver = el("input",
    { type: "text", list: "versions", required: true, value: version || f.versions[0] || "",
    "aria-label": "Version" });
  const ms = el("select", { "aria-label": "Milestone" },
    el("option", { value: "" }, "Named after the version"),
    f.milestones.map((m) =>
      el("option", { value: m.id, selected: m.id === milestone }, `${m.id} · ${m.title}`)));
  return el("form", { onsubmit: (e) => {
    e.preventDefault();
    location.hash = `#/release/${enc(f.system)}/${enc(ver.value.trim())}` + (ms.value ?
      `?milestone=${enc(ms.value)}` : "");
  } }, sys, el("label", {}, "Version ", ver),
    el("datalist", { id: "versions" }, f.versions.map((v) => el("option", { value: v }))),
  el("label", {}, "Milestone ", ms), el("button", { type: "submit", class: "primary" }, "Show"));
}

// As `release diff` and `release notes` list them.
function releaseBody(r) {
  const link = (o) => el("a", { href: itemHref(o) },
    el("span", { class: "id" }, label(o.system, o.id)), " ", o.title);
  const tickets = (list, status) => list.length
    ? el("ul", {}, list.map((o) =>
      el("li", {}, link(o), status && o.status ?
      [" ", el("span", { class: "tag" }, o.status)] : null)))
    : el("p", { class: "muted" }, "(none)");
  const loose = r.commits.filter((c) => !c.tickets.length);
  const entries = (title, list) => [el("h3", {}, title), el("ul", {}, list.map((t) =>
    el("li", {}, link(t.ticket), t.requirements.length ?
      [" (", t.requirements.flatMap((q, i) =>
        [i ? ", " : null, el("a", { href: itemHref(q) }, q.id)]), ")"] : null)))];
  const notes = [
    ...r.groups.map((g) => entries(g.label, g.tickets)),
    r.partly_included.length ? entries("Partly included", r.partly_included) : null,
    loose.length ? [el("h3", {}, "Commits without a ticket"), el("ul", {}, loose.map((c) =>
      el("li", {}, el("a", { href: itemHref({ system: "", kind: "commit", id: c.hash }) }, c.hash),
        " ", c.subject)))] : null,
    !r.groups.length && !r.partly_included.length && !loose.length ? el("p", { class: "muted" }, "(none)") : null,
  ];
  const body = {
    "Planned, not shipped": tickets(r.planned_not_shipped),
    "Shipped, not planned": tickets(r.shipped_not_planned),
    "Release notes": notes,
    Planned: tickets(r.planned, true),
  };
  const end = r.tagged ? r.tag : `HEAD (no tag ${r.tag} yet)`;
  return [el("p", { class: "muted" },
    `From ${r.previous || "the first commit"} to ${end}, ${r.commits.length} commits. `,
    `${r.planned.length} planned, ${r.shipped.length} shipped.`),
  ...RELEASE_SECTIONS.map((s) => el("section", { "aria-label": s }, el("h2", {}, s), body[s]))];
}

