// Save for SolidCraft (#189): the part, or the one question that is missing for it, or why there is none; and the file. What to
// ask and what can be built, only the rules of the plugin say (plugin/page/src/make.rs): here the answer of the person goes into
// the work. The steps by hand are closed below it, for who wants to look at a size or change it. Original code.

import { write } from "./check.js";
import { setUnit } from "./filled-in.js";
import { agrees, doubt } from "./judge.js";
import { newKey, showStep2 } from "./mark.js";
import { lookAt, makeFile } from "./rules.js";
import { savable } from "./savable.js";
import { download, openSize } from "./save.js";
import schemas from "./schema.js";
import { drawingOf } from "./sheet-picture.js";
import { remember, WORDS } from "./unit.js";
import { parseValue, showShort } from "./values.js";
import { nextId } from "./views.js";
import { $, app, say } from "./work.js";

const MOST = 6; // buttons of sizes to check that are shown at once
const FIELDS = { unit: "under Check the sizes", times: (before) => `Type only the number behind ${before}.`, limits: "These are two limits. Type one number.", tolerance: "Type only the number, without a tolerance." };
let turn = 0; // an answer to an older question changes nothing
let asked = ""; // the work as it was asked about last
let now = null; // {state, ...}: the newest answer
let own = { work: null, before: new Map(), notInTheMiddle: false }; // what the person has said here: id -> the words that stood beside the size before

const mine = () => (own.work === app.work ? own : (own = { work: app.work, before: new Map(), notInTheMiddle: false }));
const lines = () => app.work?.drawing.lines ?? app.reading?.result.lines ?? null;
const isGuess = ({ unit_from: from }) => ["last_time", "default"].includes(from);

// The question for the rules. The lines are in it also when the person wants none in the file of the sizes.
function question() {
  const { work, reading } = app;
  const { before, notInTheMiddle } = mine();
  const { file, wrong } = savable({ ...work, drawing: { ...work.drawing, lines: lines(), file_name: [...app.file.name].slice(0, 255).join("") } }, schemas);
  if (wrong) return null;
  const doubts = {};
  file.dimensions.forEach(({ id }, i) => {
    const d = work.dimensions.find((x) => x.id === id);
    // What the person has just said beside a size is no doubt about it.
    const why = doubt(before.has(id) ? { ...d, words: before.get(id) } : d, work.drawing, reading);
    if (why && d.kind !== "note") doubts[i] = [`${why.text}.`];
  });
  return JSON.stringify({ file, doubts, not_in_the_middle: notInTheMiddle });
}

function button(text, press) {
  const b = document.createElement("button");
  Object.assign(b, { type: "button", textContent: text, onclick: press });
  return b;
}

// Opens the steps below, which are closed as long as nobody needs them.
export function openSteps() {
  $("all-steps").open = true;
}

const sizeOf = (i) => app.work.dimensions[i];
function toSize(i) {
  openSteps();
  openSize(sizeOf(i).id);
}

// The person has answered: the work has changed, and the rules look at it again.
function said() {
  if (app.step === 2) showStep2();
  $("make-value").value = "";
  look(true);
}

const NONE = { about: null, words: null, belongs_to: null, tolerance: null, count: 1, view: null, read_by: { who: "person", name: null }, confidence: null, doubtful: false, other_readings: [], corrected_from: null, confirmed: true };
function typed(e) {
  e.preventDefault();
  const { drawing, dimensions } = app.work;
  const text = $("make-value").value.trim();
  const { value, error } = parseValue(text, "length", drawing.unit, FIELDS);
  const thick = now.what === "thickness";
  const d = { id: nextId("d", dimensions), key: newKey(), kind: "length", name: thick ? "thickness" : null, text, value, unit: drawing.unit, points: thick ? [] : now.points, ...structuredClone(NONE) };
  // The part would be refused with it anyway, and then nobody knows which number it was.
  const wrong = error ?? (agrees(d, drawing) === false ? `The lines of the drawing say something else than ${text}. Check your number.` : "");
  $("make-error").textContent = wrong;
  if (wrong) return $("make-value").focus();
  dimensions.push(d);
  return said();
}

function choose({ words, projection, unit }) {
  const { work } = app;
  if (unit) {
    setUnit(work, unit);
    work.drawing.unit_from = "person";
    remember(unit);
  }
  if (projection) work.drawing.projection = projection;
  if (words) {
    for (const d of now.sizes.map(sizeOf)) {
      if (!mine().before.has(d.id)) mine().before.set(d.id, d.words);
      d.corrected_from ??= { text: d.text, value: d.value };
      d.words = [d.words, words].filter(Boolean).join(", ");
    }
  }
  said();
}

function no() {
  if (now.what !== "middle") return toSize(now.sizes[0]);
  mine().notInTheMiddle = true;
  return look(true);
}

function showQuestion() {
  const { what, text, choices, points } = now;
  const field = !choices.length;
  $("make-question").textContent = text;
  $("make-form").hidden = !field;
  $("make-label").textContent = `${what === "thickness" ? "Thickness" : "Distance"} in ${WORDS[app.work.drawing.unit]}`;
  $("make-error").textContent = "";
  $("make-choices").replaceChildren(...choices.map((c) => button(c.say, () => choose(c))), ...(["middle", "through"].includes(what) ? [button("No", no)] : []));
  if (points) {
    app.stage.set({ chosen: null, points, kind: "asked", tool: false });
    app.stage.reveal(points);
  }
}

const list = (id, all) => $(id).replaceChildren(...all.map((x) => {
  const li = document.createElement("li");
  li.append(x);
  return li;
}));

function showPart() {
  const { check, open, assumed, not } = now;
  const first = check.slice(0, MOST);
  $("make-look").hidden = !check.length;
  $("make-look-text").textContent = `${check.length === 1 ? "One size is" : `${check.length} sizes are`} not sure. Compare ${check.length === 1 ? "it" : "them"} with the drawing, now or in SolidCraft, where ${check.length === 1 ? "it is" : "they are"} marked "check this":`;
  list("make-sizes", first.map(({ size, why }) => {
    const b = button(showShort(sizeOf(size)), () => toSize(size));
    const p = document.createElement("p");
    p.append(b, ` ${why}`);
    return p;
  }));
  $("make-more").hidden = check.length <= MOST;
  $("make-more").textContent = `And ${check.length - MOST} more, in the list below.`;
  $("make-open").hidden = !open.length;
  $("make-took").hidden = !(assumed.length + not.length);
  list("make-assumed", [...assumed, ...not.map((text) => `Not in the part: ${text}`)]);
}

function show() {
  const { state } = now;
  const text = {
    can: () => `The part: ${now.measures}`,
    ask: () => "", // the question itself stands there
    cannot: () => `No part can be made from this drawing yet: ${now.rule}${now.about ? ` (${now.about})` : ""}.`,
    open: () => "The page has found no size on this drawing. Mark the sizes below.",
    unknown: () => "The page cannot make the part now: a piece of it did not load. Reload the page.",
  }[state]();
  $("make-said").textContent = text;
  $("make-said").className = `result ${{ can: "large good", cannot: "bad", unknown: "bad" }[state] ?? ""}`;
  $("make-advice").textContent = state === "cannot" ? now.advice.replace(/^./, (c) => c.toUpperCase()) : "";
  $("make-ask").hidden = state !== "ask";
  $("make-part").hidden = state !== "can";
  $("make-save").hidden = !["can", "ask"].includes(state);
  $("make-save").disabled = state !== "can";
  $("make-to-size").hidden = !(state === "cannot" && now.sizes.length);
  $("make-done").hidden = true;
  if (state === "ask") showQuestion();
  if (state === "can") showPart();
}

const UNIT = { state: "ask", what: "unit", text: "Are the sizes in millimeters or in inches? The drawing does not say it.", sizes: [], choices: [{ say: "Millimeters", unit: "mm" }, { say: "Inches", unit: "inch" }] };

// Asks the rules again when the work is another one than before. `answered`: the person has just answered here, and the next
// question or the button gets the focus.
async function look(answered = false) {
  if ($("make").hidden) return;
  const { work } = app;
  const { drawing } = work;
  asked = write(work);
  turn += 1;
  const mine = turn;
  const text = question();
  $("make-save").disabled = true;
  const answer = isGuess(drawing) && work.dimensions.length ? UNIT : await lookAt(text);
  if (mine !== turn || answer === undefined || app.work !== work) return;
  const points = now?.points && app.stage.points === now.points;
  now = answer ?? { state: "unknown" };
  if (points) app.stage.set({ points: [], kind: null });
  show();
  if (["cannot", "open"].includes(now.state)) openSteps();
  if (!answered) return;
  const next = now.state === "can" ? $("make-save") : now.state !== "ask" ? $("make-title") : now.choices.length ? $("make-choices").firstChild : $("make-value");
  next.focus({ preventScroll: true });
}

const stem = () => app.file.name.replace(/\.[^.]*$/, "") || "drawing";

async function save() {
  const { work, stage: { page } } = app;
  const text = question();
  $("make-save").disabled = true;
  $("make-said").textContent = "Making the part...";
  try {
    const picture = await drawingOf(page.bitmap, work.drawing);
    const answer = await makeFile(text, picture);
    if (app.work !== work) return undefined;
    if (answer?.state !== "saved") {
      now = answer ?? { state: "unknown" };
      return show();
    }
    const name = `${stem()}.sc`;
    download(new Blob([answer.bytes], { type: "application/octet-stream" }), name);
    Object.assign(app, { saved: write(work), untouched: null });
    show();
    $("make-done").hidden = false;
    $("make-name").textContent = name;
    return say("Saved. Open the file in SolidCraft.");
  } catch (e) {
    show();
    return say(`Not saved. ${e.message}`, true);
  }
}

// A drawing is on the screen. `fresh`: nobody has worked on it before.
export function startPart(fresh) {
  const has = Boolean(lines());
  $("make").hidden = !has;
  $("all-steps").open = !has || !fresh;
  now = null;
  if (!has) return;
  $("make-said").textContent = "Looking at the drawing...";
  $("make-said").className = "result";
  for (const id of ["make-ask", "make-part", "make-done", "make-save", "make-to-size"]) $(id).hidden = true;
  $("make-advice").textContent = "";
  look();
}

export const isClosed = () => !$("make").hidden && !$("all-steps").open;
export const isBelow = () => !$("make").hidden && $("all-steps").open;

export function startMake() {
  $("make-form").onsubmit = typed;
  $("make-save").onclick = save;
  $("make-to-size").onclick = () => toSize(now.sizes[0]);
  // Whatever the person does in the steps can change the part. Some changes wait for an answer in a window of the page.
  let soon = 0;
  const changed = () => {
    clearTimeout(soon);
    soon = setTimeout(() => {
      if (app.work && now && !$("work").hidden && write(app.work) !== asked) look();
    }, 150);
  };
  for (const kind of ["click", "change", "submit", "keyup", "pointerup"]) document.addEventListener(kind, changed);
  $("ask").addEventListener("close", changed);
}
