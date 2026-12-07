/* sdlc ui (issue #115): polls /api/run and the selected step every 5 s.
   Untrusted text reaches the DOM only through textContent. */
"use strict";

const POLL_MS = 5000;
const $ = (id) => document.getElementById(id);

function readHash() {
  const p = new URLSearchParams(location.hash.slice(1));
  return { step: p.get("step") || "", epic: p.get("epic") || "", status: p.get("status") || "" };
}

function writeHash(sel) {
  const p = new URLSearchParams();
  for (const k of ["step", "epic", "status"]) {
    if (sel[k]) p.set(k, sel[k]);
  }
  const next = p.toString();
  if (location.hash.slice(1) !== next) history.replaceState(null, "", next ? "#" + next : location.pathname);
}

let sel = readHash();
let last = null;

function el(tag, text, cls) {
  const e = document.createElement(tag);
  if (text !== undefined && text !== null) e.textContent = String(text);
  if (cls) e.className = cls;
  return e;
}

function safeLink(url, text) {
  if (!url) return el("span", text == null ? "" : text);
  let u;
  try { u = new URL(url); } catch (e) { return el("span", text); }
  if (u.protocol !== "https:" || u.hostname !== "github.com") return el("span", text);
  const a = el("a", text);
  a.href = u.href;
  a.rel = "noopener noreferrer";
  a.target = "_blank";
  return a;
}

function row(cells, cls) {
  const tr = el("tr", null, cls);
  for (const c of cells) {
    const td = el("td");
    if (c instanceof Node) td.appendChild(c); else td.textContent = c == null ? "" : String(c);
    tr.appendChild(td);
  }
  return tr;
}

function statusCell(s) { return el("span", s, "status-" + s); }
function money(x) { return "$" + Number(x || 0).toFixed(2); }

function fill(id, rows) {
  const body = $(id);
  body.replaceChildren(...rows);
}

function notice(text) {
  const n = $("notice");
  n.textContent = text || "";
  n.hidden = !text;
}

function syncOptions(select, values, current) {
  const want = ["", ...values.map(String)];
  const have = Array.from(select.options).map((o) => o.value);
  if (want.join("|") !== have.join("|")) {
    select.replaceChildren(...want.map((v) => { const o = el("option", v || "all"); o.value = v; return o; }));
  }
  select.value = want.includes(current) ? current : "";
}

function matches(item) {
  if (sel.epic && String(item.epic) !== sel.epic) return false;
  if (sel.status && item.status !== sel.status) return false;
  return true;
}

const ORDER = ["running", "pending", "blocked", "escalated", "passed"];
function rank(s) { const i = ORDER.indexOf(s); return i < 0 ? ORDER.length : i; }

function renderRun(v) {
  const h = v.header;
  if (last && last.header.run_id !== h.run_id && sel.step) {  // another run: its steps differ
    sel.step = "";
    writeHash(sel);
    $("step-panel").hidden = true;
  }
  last = v;
  $("title").textContent = "run " + h.run_id;
  const lines = [
    "kind=" + h.kind + "  status=" + h.status + "  exit=" + (h.exit_code == null ? "-" : h.exit_code) + (h.dry_run ? "  dry-run" : ""),
    h.usage_line,
  ];
  if (h.limit_line) lines.push(h.limit_line);
  if (h.pause_line) lines.push(h.pause_line);
  if (v.stale) lines.push("(stale: state.json is being rewritten; showing the last good read)");
  $("header").replaceChildren(...lines.map((t) => el("div", t)));
  const b = v.budget;
  $("budget-text").textContent = "budget: spent " + money(b.spent) + " reserved " + money(b.reserved) +
    " of " + money(b.limit) + " (" + Math.round(b.share * 100) + "%)" + (b.exhausted ? "  (exhausted)" : "");
  const bar = $("budget-bar");
  bar.style.width = Math.min(100, Math.round(b.share * 100)) + "%";
  bar.classList.toggle("high", b.share >= 0.8);

  syncOptions($("filter-epic"), v.epics, sel.epic);
  const statuses = Array.from(new Set(v.board.map((u) => u.status).concat(v.steps.map((s) => s.status)))).sort();
  syncOptions($("filter-status"), statuses, sel.status);

  const now = [];
  for (const r of v.now.running) {
    now.push(el("div", "running: #" + r.seq + " " + r.scope + " " + r.stage + "/" + r.step +
      " by " + (r.agent_role || "-") + " (" + (r.model || "default model") + ")" +
      ", started " + r.started_at +
      (r.elapsed_s == null ? "" : ", " + Math.round(r.elapsed_s / 60) + " min") +
      ", cap " + money(r.cap)));
  }
  for (const w of v.now.waiting) now.push(el("div", w.status + ": " + w.scope + "/" + w.stage + ": " + w.reason));
  for (const e of v.now.escalations) {
    const d = el("div", "escalation: " + e.scope + " ");
    d.appendChild(safeLink(e.issue_url, e.issue == null ? "" : "issue #" + e.issue));
    d.appendChild(document.createTextNode(": " + e.reason));
    now.push(d);
  }
  for (const a of v.now.awaiting) {
    const d = el("div", "awaiting owner: ");
    d.appendChild(safeLink(a.pr_url, "PR #" + a.pr));
    d.appendChild(document.createTextNode(" for " + a.scope + "/" + a.stage + " since " + a.since));
    now.push(d);
  }
  for (const line of v.now.owner_review) now.push(el("div", line));
  if (!now.length) now.push(el("div", "nothing running", "muted"));
  $("now").replaceChildren(...now);

  const board = v.board.filter(matches).slice().sort((a, b) => rank(a.status) - rank(b.status));
  const boardRows = [];
  board.forEach((u, i) => {
    if (i === 0 || board[i - 1].status !== u.status) {  // one group per status
      const n = board.filter((x) => x.status === u.status).length;
      const tr = el("tr", null, "group");
      const td = el("td", u.status + " (" + n + ")");
      td.colSpan = 8;
      tr.appendChild(td);
      boardRows.push(tr);
    }
    boardRows.push(row([
      u.scope, u.epic, u.stage, statusCell(u.status), u.round,
      safeLink(u.pr_url, u.pr == null ? "" : "#" + u.pr),
      safeLink(u.issue_url, u.issue == null ? "" : "#" + u.issue),
      u.reason,
    ]));
  });
  fill("board", boardRows);

  fill("steps", v.steps.filter(matches).slice().reverse().map((s) => {
    const tr = row([s.seq, s.scope, s.stage, s.step, s.round, s.agent_role, statusCell(s.status), s.outcome, money(s.cost)],
      "clickable" + (String(s.seq) === sel.step ? " selected" : ""));
    tr.addEventListener("click", () => { sel.step = String(s.seq); writeHash(sel); refreshStep(); renderRun(last); });
    return tr;
  }));

  const costRow = (r) => row([r.key, r.attempts, r.tokens, money(r.cost_usd), r.incomplete]);
  fill("cost-agent", v.costs.by_agent.map(costRow).concat([costRow(v.costs.total)]));
  fill("cost-scope", v.costs.by_scope.map(costRow));
}

function renderStep(s) {
  $("step-panel").hidden = false;
  $("step-title").textContent = "Step #" + s.seq + " " + s.scope + " " + s.stage + "/" + s.step;
  const meta = [
    ["status", s.status], ["outcome", s.outcome], ["cost", money(s.cost) + " of cap " + money(s.cap)],
    ["agent", s.agent_role], ["model", s.model], ["started", s.started_at], ["finished", s.finished_at],
    ["reason", s.reason],
  ];
  const dl = [];
  for (const [k, val] of meta) {
    if (val == null || val === "") continue;
    dl.push(el("dt", k), el("dd", val));
  }
  $("step-meta").replaceChildren(...dl);
  const q = $("step-questions");
  const hasQ = s.open_questions != null && !(Array.isArray(s.open_questions) && !s.open_questions.length);
  q.hidden = !hasQ;
  q.textContent = hasQ ? "open questions:\n" + JSON.stringify(s.open_questions, null, 2) : "";
  const text = s.log_missing ? "(no log yet: the step log is written when the step ends)" : s.log;
  const log = $("step-log");
  if (log.textContent !== text) log.textContent = text;  // keep scroll and text selection
}

async function getJson(path) {
  const r = await fetch(path, { cache: "no-store" });
  let body = null;
  try { body = await r.json(); } catch (e) { body = null; }
  return { status: r.status, body };
}

async function refreshRun() {
  try {
    const { status, body } = await getJson("/api/run");
    if (status === 200) { notice(""); renderRun(body); }
    else if (status === 503) notice("waiting for state.json");
    else notice((body && body.error) || "error " + status);
  } catch (e) {
    notice("cannot reach the sdlc ui server");
  }
}

async function refreshStep() {
  if (!sel.step) { $("step-panel").hidden = true; return; }
  try {
    const { status, body } = await getJson("/api/step/" + encodeURIComponent(sel.step));
    if (status === 200 && body.seq === Number(sel.step) && (!last || body.run_id === last.header.run_id)) renderStep(body);
    else if (status === 404) { $("step-panel").hidden = true; }
  } catch (e) { /* keep the last view; the next poll retries */ }
}

function onFilter() {
  sel.epic = $("filter-epic").value;
  sel.status = $("filter-status").value;
  writeHash(sel);
  if (last) renderRun(last);
}

function tick() { refreshRun(); refreshStep(); }

document.addEventListener("DOMContentLoaded", () => {
  $("filter-epic").addEventListener("change", onFilter);
  $("filter-status").addEventListener("change", onFilter);
  window.addEventListener("hashchange", () => { sel = readHash(); refreshStep(); if (last) renderRun(last); });
  tick();
  setInterval(tick, POLL_MS);
});
