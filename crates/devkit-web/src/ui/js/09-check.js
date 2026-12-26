// ---- check: findings, matrix and renumbering (docs/design/repository-check-ux.md) ----

const checks = { data: null, key: "", asked: 0, matrix: null, matrixKey: "" };
const tick = (text, on, onchange) => {
  const input = el("input", { type: "checkbox", checked: on, onchange });
  return { input, label: el("label", {}, input, " ", text) };
};
const checkTabs = (current) => el("nav", { class: "tabs", "aria-label": "Check" },
  [["Findings", "#/check"], ["Matrix", "#/check/matrix/requirement/test"]].map(([name, href]) =>
    el("a", { href, "aria-current": name === current ? "page" : null }, name)));

// The controls stay in place while the lists below them are drawn again, so typing is not lost.
const errorsBox = tick("Errors", true, () => drawFindings());
const warningsBox = tick("Warnings", true, () => drawFindings());
const SINCE = el("input", { type: "text", id: "since", "aria-label": "Commits since",
  placeholder: "tag or revision", value: remember("devkit.since") || "", onchange: () =>
  { remember("devkit.since", SINCE.value.trim()); loadFindings(); } });
const sinceError = el("span", { class: "error", role: "alert" });
const findingCount = el("span", { class: "muted", role: "status" });
const findingList = el("div", {});
const findingsPage = el("div", { class: "page check" }, checkTabs("Findings"),
  el("div", { class: "bar" }, errorsBox.label, warningsBox.label,
    el("label", {}, "Commits since ", SINCE), sinceError, findingCount), findingList);

function loadCheck() {
  return state.item[0] === "matrix" ? loadMatrix() : loadFindings();
}

const many = (n, what) => `${n} ${what}${n === 1 ? "" : "s"}`;

async function loadFindings() {
  const q = new URLSearchParams({ systems: state.selected.join(","),
    since: remember("devkit.since") || "" });
  if ($("view").firstElementChild !== findingsPage) { hidePanel(); paint(findingsPage); }
  // What is shown for other systems or commits does not stand for these.
  if (checks.key !== String(q)) checks.data = null;
  checks.key = String(q);
  if (checks.data) findingCount.textContent = `${countText()}, updating`;
  else drawFindings();
  const asked = ++checks.asked;
  const r = await api("GET", "/api/check?" + q);
  if (asked !== checks.asked) return;
  if (!r.ok) {
    findingCount.textContent = checks.data ? countText() : "";
    if (!checks.data) findingList.replaceChildren();
    return say(r.data ? r.data.error : "cannot check the repository");
  }
  checks.data = r.data;
  $("check-errors").textContent = r.data.errors || "";
  drawFindings();
}

const countText = () =>
  `${many(checks.data.errors, "error")}, ${many(checks.data.warnings, "warning")}`;

function drawFindings() {
  const d = checks.data;
  sinceError.textContent = (d && d.since_error) || "";
  findingCount.textContent = d ? countText() : "";
  if (!d) return findingList.replaceChildren(el("p", { class: "muted" }, "Checking…"));
  const shown = d.findings.filter((f) =>
    (f.severity === "error" ? errorsBox : warningsBox).input.checked);
  if (!shown.length) {
    const commits = d.since_error ? "" :
      d.since ? ` Commits since ${d.since} were checked.` : " No commits were checked.";
    return findingList.replaceChildren(el("p", { class: "muted" }, d.findings.length ?
      `${many(d.findings.length, "finding")} of a kind that is not ticked.` :
      "No findings." + commits));
  }
  const files = new Map();
  for (const f of shown) (files.get(f.path) || files.set(f.path, []).get(f.path)).push(f);
  findingList.replaceChildren(...[...files].map(([path, found]) =>
    el("section", { "aria-label": path }, el("h2", {}, path),
      el("ul", {}, found.map(findingRow)))));
}

function findingRow(f) {
  const href = findingHref(f);
  return el("li", { class: "finding" },
    el("span", { class: f.severity === "error" ? "missing" : "muted" }, f.severity),
    el("span", { class: "muted" }, f.line || ""), el("span", { class: "id" }, f.rule),
    href ? el("a", { href }, f.message) : el("span", {}, f.message),
    f.renumber ? el("button", { type: "button", onclick: () =>
      renumber(f.path, f.item.id, f.line) }, "Renumber…") : null);
}

function findingHref(f) {
  if (f.path.startsWith("commit ")) return `#/item/-/commit/${enc(f.path.slice(7))}`;
  return f.item && itemHref(f.item);
}

// ---- matrix ----

const kindSelect = (name) => el("select", { "aria-label": name, onchange: () => {
  location.hash = `#/check/matrix/${FROM.value}/${TO.value}`; } },
  Object.entries(KINDS).map(([k, text]) => el("option", { value: k }, text)));
const FROM = kindSelect("From"), TO = kindSelect("To");
const gapsBox = tick("Only gaps", false, () => drawMatrix());
const futureBox = tick("Future requirements", false, () => loadMatrix());
const matrixList = el("div", {});
const matrixPage = el("div", { class: "page check" }, checkTabs("Matrix"),
  el("div", { class: "bar" }, el("label", {}, "From ", FROM), el("label", {}, "To ", TO),
    gapsBox.label, futureBox.label), matrixList);

async function loadMatrix() {
  const at = state.item, from = at[1] || "requirement", to = at[2] || "test";
  FROM.value = from;
  TO.value = to;
  if ($("view").firstElementChild !== matrixPage) { hidePanel(); paint(matrixPage); }
  const q = new URLSearchParams({ systems: state.selected.join(","), from, to,
    future: futureBox.input.checked ? "1" : "" });
  if (checks.matrixKey !== String(q)) checks.matrix = null;
  checks.matrixKey = String(q);
  drawMatrix();
  const r = await api("GET", "/api/matrix?" + q);
  if (checks.matrixKey !== String(q)) return;
  if (!r.ok) {
    if (!checks.matrix) matrixList.replaceChildren();
    return say(r.data ? r.data.error : "cannot read the matrix");
  }
  checks.matrix = r.data;
  drawMatrix();
}

const itemLink = (o) => el("a", { href: itemHref(o) },
  el("span", { class: "id" }, label(o.system, o.id)), o.title === o.id ? "" : ` ${o.title}`);

function drawMatrix() {
  const d = checks.matrix;
  if (!d) return matrixList.replaceChildren(el("p", { class: "muted" }, "Checking…"));
  const gaps = d.rows.filter((r) => !r.targets.length);
  const rows = gapsBox.input.checked ? gaps : d.rows;
  matrixList.replaceChildren(
    el("p", {}, `${gaps.length} of ${d.rows.length} ${d.from} items reach no ${d.to} item.`),
    rows.length ? el("table", {}, el("thead", {}, el("tr", {}, [KINDS[d.from], KINDS[d.to], "Path"]
      .map((h) => el("th", { scope: "col" }, h)))),
    el("tbody", {}, rows.map((r) => (r.targets.length ? r.targets : [null]).map((t, i) =>
      el("tr", {}, el("td", {}, i ? null : itemLink(r.source)),
        el("td", {}, t ? itemLink(t.item) : el("span", { class: "missing" }, "none")),
        el("td", { class: "muted" }, t ? t.path.map((h, n) => (n < t.path.length - 1 ?
          `${h.relation} ${h.item.id} > ` : h.relation)).join("") : null))))))
      : "");
}

// ---- renumbering (WEB-022) ----

const linesText = (f) => `${f.lines.length === 1 ? "line" : "lines"} ${f.lines.join(", ")}`;

// Says what giving the item another number will change, and does it once confirmed.
async function renumber(path, id, line) {
  const ask = { path, id, line: line || 0, rewrite: [] };
  const first = await api("POST", "/api/renumber/plan", ask);
  if (!first.ok) return say(first.data ? first.data.error : "cannot renumber the item");
  const dialog = el("dialog", { class: "renumber", "aria-label": "Renumber" });
  dialog.addEventListener("close", () => dialog.remove());
  // Esc closes the dialog, not the reader behind it.
  dialog.addEventListener("keydown", (e) => e.stopPropagation());
  let asked = 0;
  const choose = async (file, on) => {
    ask.rewrite = on ? [...ask.rewrite, file] : ask.rewrite.filter((f) => f !== file);
    const turn = ++asked;
    go.disabled = true;
    const r = await api("POST", "/api/renumber/plan", ask);
    if (turn !== asked) return;
    if (r.ok) return draw(r.data);
    ask.rewrite = plan.shared.filter((f) => f.rewrite).map((f) => f.path);
    draw(plan, r.data ? r.data.error : "cannot renumber the item");
  };
  const go = el("button", { type: "button", class: "primary", onclick: async () => {
    asked++;
    go.disabled = true;
    go.textContent = "Renumbering…";
    for (const f of dialog.querySelectorAll("fieldset")) f.disabled = true;
    // The page behind is not refreshed until the item it may show has its new address.
    let done;
    state.writing = new Promise((ok) => { done = ok; });
    try {
      const r = await api("POST", "/api/renumber", { ...ask, version: plan.version });
      if (r.ok) { dialog.close(); return await renumbered(r.data); }
      failed(r);
    } catch { failed({}); } finally { done(); }
  } });
  const failed = (r) => {
    const why = r.data ? r.data.error : "renumbering failed";
    draw((r.data && r.data.current) || plan, why);
  };
  let plan;
  const draw = (p, why) => {
    plan = p;
    go.disabled = false;
    go.textContent = "Renumber";
    const focused = dialog.contains(document.activeElement) && document.activeElement.value;
    dialog.replaceChildren(
      el("h2", {}, `Renumber ${p.old} "${p.item.title}" to ${p.new}`),
      why ? el("p", { class: "error", role: "alert" }, why) : "",
      p.moved ? el("p", {}, `File: ${p.moved[0]} -> ${p.moved[1].split("/").pop()}`) : "",
      p.updated.length ? el("p", {}, `Updated: ${p.updated.join(", ")}`) : "",
      p.shared.length ? el("fieldset", {},
        el("legend", {}, `Left unchanged, because another item is ${p.old} too. ` +
          "Tick a file to change its references as well."),
        p.shared.map((f) => el("label", {}, el("input", { type: "checkbox", value: f.path,
          checked: f.rewrite, onchange: (e) => choose(f.path, e.target.checked) }),
        ` ${f.path} `, el("span", { class: "muted" }, linesText(f))))) : "",
      el("div", { class: "add" },
        el("button", { type: "button", onclick: () => dialog.close() }, "Cancel"), go));
    if (focused) dialog.querySelector(`input[value="${CSS.escape(focused)}"]`)?.focus();
  };
  draw(first.data);
  document.body.append(dialog);
  dialog.showModal();
}

// The item is shown under its new ID: in the reader beside the board, or on its page.
async function renumbered(d) {
  const beside = d.item.kind === "ticket" && ["board", "planning"].includes(state.view);
  leave();
  if (beside) { await refresh(); await openTicket(d.item.system, d.new);
    } else location.hash = itemHref({ system: d.item.system, kind: d.item.kind, id: d.new });
  const left = d.shared.filter((f) => !f.rewrite).map((f) => `${f.path} ${linesText(f)}`);
  say(`Renumbered ${d.old} to ${d.new}${d.committed ? `, committed: ${d.committed}` : ""}.` +
    (left.length ? ` References to ${d.old} left unchanged: ${left.join("; ")}.` : ""), !left.length);
}

