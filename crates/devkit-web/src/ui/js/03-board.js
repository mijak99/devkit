// ---- board ----

async function fetchBoard(system, filtered) {
  const q = filtered ? filterQuery() : new URLSearchParams();
  q.set("system", system);
  if ($("show-completed").checked) q.set("completed", "1");
  if ($("show-archived").checked) q.set("archived", "1");
  const r = await api("GET", "/api/board?" + q);
  if (!r.ok) { say(r.data ? r.data.error : "cannot load the board"); return null; }
  state.boards[system] = r.data;
  return r.data;
}

// The reader named in the address (`?open=<system>/<id>`), after a view has loaded.
function reopen() {
  const o = state.query && state.query.get("open");
  if (!o || state.open) return;
  const [s, id] = o.split("/").map(decodeURIComponent);
  if (s && id) openTicket(s, id);
}

// The statuses of a system, for the reader on any view.
async function boardOf(system) {
  return state.boards[system] || fetchBoard(system, true);
}

async function loadBoard() {
  const boards = (await Promise.all(state.selected.map((s) =>
    fetchBoard(s, true)))).filter(Boolean);
  if (state.view !== "board") return;
  const many = state.selected.length > 1;
  paint(...boards.map((b) => {
    const columns = el("div", { class: "board" }, b.statuses.map((status) => columnEl(b, status)));
    return many ? el("section", { class: "lane", "aria-label": b.system }, el("h2", {}, b.system),
      columns) : columns;
  }));
  // The toggles add tickets from backlog/completed and the archive; say so when there are none.
  const none = ["completed", "archived"].filter((l) =>
    $("show-" + l).checked && !boards.some((b) => b.tickets.some((t) => t.location === l)));
  if (none.length) say(
    `No ${none.join(" or ")} tickets: Done tickets stay in the Done column until \`backlog cleanup\` moves them to backlog/completed.`, true);
  reopen();
}

function column(board, status) {
  return board.tickets.filter((t) => (t.status || "").toLowerCase() === status.toLowerCase());
}

function columnEl(board, status) {
  const tickets = column(board, status);
  // WEB-016: the last column is folded unless the browser chose to unfold it.
  const foldable = status === board.statuses[board.statuses.length - 1];
  const folded = foldable && remember("devkit.doneOpen") !== "1";
  const flip = () => { remember("devkit.doneOpen", folded ? "1" : "0"); refresh(); };
  const toggle = foldable ?
    el("button", { class: "fold", type: "button", "aria-expanded": String(!folded),
    onclick: flip }, folded ? "Unfold" : "Fold") : null;
  const col = el("section",
    { class: `column${folded ? " folded" : ""}`, "data-status": status,
    "data-tone": tone(board.statuses, status) },
    el("h2", {}, status, " ", el("span", { class: "count" }, tickets.length), toggle),
    el("ul", { class: "cards" }, folded ?
      (tickets.length ? el("li", {},
      el("button", { class: "unfold", type: "button", onclick: flip },
      `${tickets.length} hidden ticket${tickets.length === 1 ? "" : "s"} – show`)) : []) :
        tickets.map((t) => card(t))));
  col.addEventListener("dragover", (e) => { e.preventDefault(); col.classList.add("drop"); });
  col.addEventListener("dragleave", () => col.classList.remove("drop"));
  col.addEventListener("drop", (e) => drop(e, col, board.system, status));
  return col;
}

function card(t, withStatus) {
  const meta = [
    withStatus === true && t.status ? el("span", { class: "tag" }, t.status) : null,
    ...t.labels.map((l) => el("span", { class: "tag" }, l)),
    ...t.assignee.map((a) => el("span", { class: "who", title: a }, initials(a))),
    t.ac_total ? [el("progress",
      { max: t.ac_total, value: t.ac_done, "aria-label": "Acceptance criteria" }),
      el("span", {}, `${t.ac_done}/${t.ac_total}`)] : null,
    t.location !== "active" ? el("span", { class: "tag" }, t.location) : null,
  ];
  const sel = state.open && state.open.system === t.system && state.open.orig.id === t.id;
  const li = el("li", { class: `card ${t.location}${sel ? " selected" : ""}`, draggable: "true",
    tabindex: "0", "data-id": t.id,
    "data-priority": (t.priority || "").toLowerCase() },
    el("div", { class: "id" }, t.id), el("div", { class: "title" }, t.title),
      el("div", { class: "meta" }, meta));
  li.addEventListener("dragstart", (e) =>
    e.dataTransfer.setData("text/plain", JSON.stringify([t.system, t.id])));
  li.addEventListener("click", () => openTicket(t.system, t.id));
  li.addEventListener("keydown", (e) => { if (e.key === "Enter") openTicket(t.system, t.id); });
  return li;
}

// WEB-002: the drop position is the first card whose middle is below the pointer.
async function drop(e, col, system, status) {
  e.preventDefault();
  col.classList.remove("drop");
  let from;
  try { from = JSON.parse(e.dataTransfer.getData("text/plain")); } catch { return; }
  const [sys, id] = from;
  if (sys !== system) return say(
    `${label(sys, id)} belongs to ${sys}; cards move only within their own system's lane.`);
  const cards = [...col.querySelectorAll(".card")].filter((c) => c.dataset.id !== id);
  const below = cards.find((c) =>
    { const r = c.getBoundingClientRect(); return e.clientY < r.top + r.height / 2; });
  const before = below ? below.dataset.id : null;
  const after = !below && cards.length ? cards[cards.length - 1].dataset.id : null;
  const card = col.parentElement.querySelector(`.card[data-id="${CSS.escape(id)}"]`);
  await move(system, id, status, after, before, card && place(card, col, before));
}

// WEB-017: shows the dropped card in its new place at once; the function returned puts it back.
function place(card, col, before) {
  const srcUl = card.parentElement, srcCol = srcUl.closest(".column"),
    next = card.nextElementSibling;
  const shift = (c, d) => {
    const n = c.querySelector(".count"), k = +n.textContent + d;
    n.textContent = k;
    const b = c.querySelector(".unfold");
    if (b) b.textContent = `${k} hidden ticket${k === 1 ? "" : "s"} – show`;
  };
  const put = (ul, anchor, c) =>
    { if (c.classList.contains("folded")) card.remove(); else ul.insertBefore(card, anchor); };
  const dstUl = col.querySelector(".cards");
  put(dstUl, before ? [...dstUl.children].find((c) => c.dataset.id === before) || null : null, col);
  if (col !== srcCol) { shift(srcCol, -1); shift(col, 1); }
  return () => { put(srcUl, next, srcCol);
    if (col !== srcCol) { shift(col, -1); shift(srcCol, 1); } };
}

async function move(system, id, status, after, before, undo) {
  const r = await api("POST", `/api/tickets/${enc(system)}/${enc(id)}/move`,
    { status, after, before });
  if (!r.ok) { if (undo) undo(); say(r.data ? r.data.error : "the move failed"); }
  await refresh();
}

