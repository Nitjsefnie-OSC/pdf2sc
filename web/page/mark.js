// Step 2 (#2): choose what to mark, set its points, type what the drawing says; the list of all
// dimensions, where a press on a row shows the place. The form's draft becomes a dimension only by a
// press of the person. Original code.

import { compare, flags, isOpen } from "./judge.js";
import { parseTolerance, parseValue, showTolerance, showValue } from "./values.js";
import { $, app, ask, collect, forms, HINTS, KINDS, mayLeave, needs, say, stopTask } from "./work.js";

const VIEWS = { front: "Front", top: "Top", bottom: "Bottom", left: "Left side", right: "Right side", back: "Back", section: "Section", detail: "Detail", other: "Another view" };
const FIELDS = ["value", "note", "about", "name", "tolerance", "count", "in-view"];
let draft = null; // {kind, points, old, first}: the dimension in the form; old is the one that is changed

// What the form holds: when it is not what it was opened with (`first`), something would get lost.
const content = () => JSON.stringify([draft.points, $("doubtful").checked, ...FIELDS.map((id) => [$(id).value, $(id).validity.badInput])]);

function typed() {
  if (!draft || content() === draft.first) return "";
  const text = $(draft.kind === "note" ? "note" : "value").value.trim() || $("name").value.trim();
  const what = draft.old ? `your change of dimension ${app.work.dimensions.indexOf(draft.old) + 1}` : `a new ${KINDS[draft.kind].toLowerCase()}`;
  return text ? `${what} (${text.length > 40 ? `${text.slice(0, 40)}...` : text})` : what;
}

function element(tag, className, text) {
  const e = document.createElement(tag);
  e.className = className;
  e.textContent = text;
  return e;
}

function row(d, i) {
  const button = element("button", "row", "");
  button.type = "button";
  button.dataset.id = d.id;
  const found = flags(d, app.work.drawing);
  button.classList.toggle("open", isOpen(found));
  button.setAttribute("aria-pressed", String(app.stage.chosen === d.id));
  const count = d.count > 1 ? `${d.count} x ` : "";
  const value = d.kind !== "note" && d.value === null ? "?" : `${count}${showValue(d)} ${showTolerance(d.tolerance)}`.trim();
  button.append(element("span", "n", String(i + 1)), element("span", "v", value));
  button.append(element("span", "k", d.name ? `${KINDS[d.kind]}: ${d.name}` : KINDS[d.kind]));
  for (const f of found) {
    const line = element("span", `flag ${f.flag}`, "");
    line.append(element("b", "", f.sign), f.text);
    button.append(line);
  }
  button.onclick = async () => {
    if (await mayLeave()) choose(app.stage.chosen === d.id ? null : d.id);
  };
  const li = document.createElement("li");
  li.append(button);
  return li;
}

export function showList() {
  const form = $("dimension");
  if ($("list").contains(form)) $("list-title").before(form);
  $("list").replaceChildren(...app.work.dimensions.map(row));
  $("list-empty").hidden = app.work.dimensions.length > 0;
  if (draft?.old) rowOf(draft.old.id)?.parentElement.append(form);
}

const rowOf = (id) => $("list").querySelector(`[data-id="${CSS.escape(id)}"]`);

// The dimension in the form as it would be saved, or {error, field}. `blank`: without its value.
function read(blank = false) {
  const { kind, points, old } = draft;
  const { unit } = app.work.drawing;
  const d = {
    id: old?.id ?? nextId("d", app.work.dimensions),
    key: old?.key ?? newKey(),
    kind,
    about: null,
    name: $("name").value.trim() || null,
    text: null,
    value: null,
    unit: kind === "angle" ? "degree" : unit,
    tolerance: null,
    count: $("count").valueAsNumber,
    points,
    view: old?.view ?? null,
    read_by: old?.read_by ?? { who: "person", name: null },
    confidence: old?.confidence ?? null,
    doubtful: $("doubtful").checked,
    other_readings: old?.other_readings ?? [],
    corrected_from: null,
    confirmed: true,
  };
  if (!Number.isInteger(d.count) || d.count < 1 || d.count > 10_000) return { error: "How many times must be a whole number, 1 or more.", field: "count" };
  if (kind === "note") {
    Object.assign(d, { about: $("about").value, unit: null, name: old?.name ?? null, text: $("note").value.trim() });
    return d.text ? { d } : { error: "Type what the note says.", field: "note" };
  }
  if (blank) {
    if (points.length || d.name) return { d };
    return { error: "Type what this size is, such as: thickness of the plate.", field: "name" };
  }
  if (kind !== "angle" && !unit) return { error: "First choose millimeters or inches in step 1.", field: "value" };
  d.text = $("value").value.trim();
  const { value, error } = parseValue(d.text, kind, unit);
  if (error) return { error, field: "value" };
  const { tolerance, error: wrong } = parseTolerance($("tolerance").value);
  if (wrong) return { error: wrong, field: "tolerance" };
  return { d: { ...d, value, tolerance } };
}

const nextId = (letter, list) => `${letter}${1 + Math.max(0, ...list.map(({ id }) => Number(id.match(/^[a-z](\d{1,9})$/)?.[1] ?? 0)))}`;

// An id is used again after its dimension is deleted, and on another page. This key never is.
export const newKey = () => [...crypto.getRandomValues(new Uint8Array(8))].map((n) => n.toString(16).padStart(2, "0")).join("");

function viewOf(choice) {
  const [how, what] = choice.split(":");
  if (how === "id") return what;
  if (how !== "kind") return null;
  const { views } = app.work.drawing;
  const view = { id: nextId("v", views), kind: what, name: null, box: null, lines_up_with: [] };
  views.push(view);
  return view.id;
}

function showViews(chosen) {
  const { views } = app.work.drawing;
  const option = (value, text) => new Option(text, value, false, value === `id:${chosen}`);
  const known = views.map((v) => option(`id:${v.id}`, v.name ? `${VIEWS[v.kind]}: ${v.name}` : VIEWS[v.kind]));
  const more = Object.entries(VIEWS).filter(([k]) => !views.some((v) => v.kind === k && !v.name)).map(([k, text]) => option(`kind:${k}`, text));
  $("in-view").replaceChildren(option("", "Not said"), ...known, ...more);
}

function live() {
  const { kind, points } = draft;
  const typed = kind === "note" ? {} : parseValue($("value").value, kind, app.work.drawing.unit);
  const d = { kind, points, value: typed.value ?? null, unit: null };
  const { text = "", good = false, bad = false } = compare(d, app.work.drawing) ?? {};
  $("measured").textContent = text;
  $("measured").classList.toggle("good", good);
  $("measured").classList.toggle("bad", bad);
  $("form-error").textContent = "";
}

function openForm(kind, points, old = null) {
  draft = { kind, points, old };
  const note = kind === "note";
  const absent = !points.length;
  const number = old ? app.work.dimensions.indexOf(old) + 1 : app.work.dimensions.length + 1;
  $("form-title").textContent = absent && !old ? "A size that is not on the drawing" : `${old ? "Change " : ""}${number}. ${KINDS[kind]}`;
  for (const id of ["about-field", "note-field"]) $(id).hidden = !note;
  for (const id of ["name-field", "tolerance-field"]) $(id).hidden = note;
  $("value-field").hidden = note;
  $("value-label").textContent = absent ? "Its value, if you know it" : "What does the drawing say?";
  $("value").placeholder = { length: "such as 120 or 3 7/16", diameter: "such as 9 or Ø9", radius: "such as 5 or R5", angle: "such as 45 or 45° 30'" }[kind] ?? "";
  $("value").value = (!note && old?.text) || "";
  $("note").value = (note && old?.text) || "";
  $("about").value = old?.about ?? "thread";
  $("name").value = old?.name ?? "";
  $("tolerance").value = showTolerance(old?.tolerance);
  $("count").value = old?.count ?? 1;
  $("doubtful").checked = old?.doubtful ?? false;
  $("more").open = Boolean(old && (old.tolerance || old.count > 1 || old.view));
  showViews(old?.view);
  $("add").textContent = !old ? "Add" : old.confirmed ? "Save the change" : "Yes, this is right";
  $("unreadable").hidden = note || Boolean(old && old.value === null);
  $("unreadable").textContent = absent ? "I do not know it" : "I cannot read it";
  $("delete").hidden = !old;
  $("dimension").hidden = false;
  draft.first = content();
  live();
  if (old) rowOf(old.id)?.parentElement.append($("dimension"));
  else {
    $("list-title").before($("dimension"));
    $(note ? "note" : absent ? "name" : "value").focus();
  }
  $("dimension").scrollIntoView({ block: "nearest" });
}

function closeForm() {
  draft = null;
  $("dimension").hidden = true;
  for (const b of document.querySelectorAll("[data-tool]")) b.setAttribute("aria-pressed", "false");
}

const pointTask = (kind) => ({
  kind,
  need: needs(kind),
  hints: HINTS[kind],
  full: (points) => openForm(kind, points),
  moved(points) {
    if (!draft) return;
    draft.points = points;
    live();
  },
  stopped: closeForm,
  stop: "mark",
});

async function startTool(button) {
  const { tool } = button.dataset;
  const on = button.getAttribute("aria-pressed") === "true";
  if (!(await mayLeave())) return undefined;
  choose(null);
  if (on) return say("Choose what you want to mark.");
  button.setAttribute("aria-pressed", "true");
  if (tool === "absent") {
    collect({ kind: null, need: 0, hints: [], full() {}, stopped: closeForm });
    say("Say which size is missing. Then you will not forget to find it out.");
    return openForm("length", []);
  }
  collect(pointTask(tool));
  return $("view").focus();
}

// Chooses a dimension (or none): its row and its place are shown, and the form has its values.
export function choose(id) {
  stopTask();
  closeForm();
  const d = app.work.dimensions.find((x) => x.id === id);
  app.stage.set({ chosen: d?.id ?? null });
  showList();
  if (!d) return;
  collect(pointTask(d.kind), d.points.length ? d.points : []);
  if (!d.points.length) collect(null);
  openForm(d.kind, d.points, d);
  app.stage.reveal(d.points);
  say(d.points.length ? `Dimension ${app.work.dimensions.indexOf(d) + 1} is marked on the drawing. Drag a point to move it.` : "This size has no place on the drawing.");
  rowOf(id).scrollIntoView({ block: "nearest" });
}

function keep(d) {
  const { old } = draft;
  const list = app.work.dimensions;
  d.view = viewOf($("in-view").value);
  if (old) {
    const first = old.corrected_from ?? { text: old.text, value: old.value };
    if (d.text !== first.text || d.value !== first.value) d.corrected_from = first;
    list[list.indexOf(old)] = d;
  } else list.push(d);
  const number = list.indexOf(d) + 1;
  choose(null);
  const open = flags(d, app.work.drawing).filter((f) => f.flag !== "corrected");
  say(`${old ? "Changed" : "Added"} ${number}: ${KINDS[d.kind]} ${showValue(d)}. ${open.length ? `${open[0].text}.` : "Choose the next one."}`);
  const next = old ? rowOf(d.id) : document.querySelector(`[data-tool="${d.points.length ? d.kind : "absent"}"]`);
  next?.focus({ preventScroll: true });
}

function submit(blank) {
  const { d, error, field } = read(blank);
  if (d) return keep(d);
  $("form-error").textContent = error;
  if (["tolerance", "count"].includes(field)) $("more").open = true;
  return $(field).focus();
}

// "I cannot read it" keeps the size without a number: a number that is typed there would get lost.
async function giveUp() {
  const lost = [$("value"), $("tolerance")].map((e) => e.value.trim()).filter(Boolean).join(" ");
  if (lost && content() !== draft.first && !(await ask(`This keeps the size without a value. Lose what you have typed (${lost})?`, "Yes, lose it"))) return;
  submit(true);
}

async function remove() {
  const { old } = draft;
  const number = app.work.dimensions.indexOf(old) + 1;
  if (!(await ask(`Delete dimension ${number} (${KINDS[old.kind]} ${showValue(old)})?`, "Delete it"))) return;
  app.work.dimensions.splice(number - 1, 1);
  choose(null);
  say(`Dimension ${number} is deleted. The numbers after it have moved up.`);
  $("title-2").focus({ preventScroll: true });
}

export function showStep2() {
  choose(null);
  for (const [key, value] of Object.entries(app.work.drawing.title_block)) $(key).value = value ?? "";
}

export async function stopMark() {
  if (!(await mayLeave())) return;
  choose(null);
  say("Choose what you want to mark.");
}

export function startMark() {
  forms.push(typed);
  for (const b of document.querySelectorAll("[data-tool]")) b.onclick = () => startTool(b);
  for (const id of ["value", "note"]) $(id).oninput = live;
  $("dimension").onsubmit = (e) => {
    e.preventDefault();
    submit(false);
  };
  $("unreadable").onclick = giveUp;
  $("delete").onclick = remove;
  $("cancel").onclick = stopMark;
  $("stop-mark").onclick = stopMark;
  for (const key of ["part_name", "drawing_number", "revision", "material", "scale"]) {
    $(key).oninput = () => { app.work.drawing.title_block[key] = $(key).value.trim() || null; };
  }
}
