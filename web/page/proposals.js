// What the page read by itself (#6): it goes into the list as proposals, the scale is set only when title block
// and lines agree, and else the person is asked. Nothing is confirmed here without a press of the person.
// Original code.

import { write } from "./check.js";
import { distance } from "./geometry.js";
import { agrees, flags, isOpen } from "./judge.js";
import { plain, showValue, unitSign } from "./values.js";
import { $, app, ask, isChanged, say } from "./work.js";

export const SURE = 0.8; // below this a proposal is not confirmed together with others
const REFERENCE = "for reference";
const WORDS = { mm: "millimeters", inch: "inches" };
const LENGTHS = ["length", "diameter", "radius"];

// app.reading: {result, hints: Map(id -> [text]), places: Map(id -> four corners), before}, or null.
// `fresh`: a new work. A saved one holds what the person kept, and gets nothing added.
export function propose(work, result, fresh = true) {
  const { drawing, dimensions } = work;
  const hints = new Map();
  const places = new Map();
  const before = { turn: drawing.turn, unit: drawing.unit };
  app.reading = { result, hints, places, before };
  if (result.state !== "read") return;
  if (fresh) {
    drawing.turn = Math.round(result.turn * 100) / 100 || 0;
    drawing.unit = result.unit;
    drawing.title_block.scale ??= result.scale.said?.text ?? null;
  }
  for (const s of result.sizes) {
    const old = dimensions.find((d) => d.read_by.who === "reader" && same(d, s) && !hints.has(d.id));
    if (!old && !fresh) continue;
    const d = old ?? {
      id: `d${dimensions.length + 1}`,
      kind: s.kind,
      about: s.about,
      name: s.reference ? REFERENCE : null,
      text: s.text,
      value: s.value,
      unit: s.kind === "note" ? null : s.kind === "angle" ? "degree" : drawing.unit,
      tolerance: s.value === null ? null : s.tolerance,
      count: s.count,
      points: s.points,
      view: null,
      read_by: { who: "reader", name: result.reader },
      confidence: s.sure,
      doubtful: s.sure < 0.6,
      other_readings: s.others.slice(0, 5),
      corrected_from: null,
      confirmed: false,
    };
    if (!old) {
      if (dimensions.length >= 2000) break;
      app.reading.first = true;
      dimensions.push(d);
    }
    hints.set(d.id, s.hints);
    places.set(d.id, s.box);
  }
  if (fresh && result.scale.state === "agree") useLines(work);
}

const same = (d, s) => d.kind === s.kind && d.points.length === s.points.length && (d.points.length ? d.points.every((p, i) => distance(p, s.points[i]) < 0.1) : (d.corrected_from?.text ?? d.text) === s.text);

export function setUnit(work, unit) {
  work.drawing.unit = unit;
  for (const d of work.dimensions) if (LENGTHS.includes(d.kind)) d.unit = unit;
}

// The scale from the lines: the longest length that fits the others becomes the known length.
function useLines(work) {
  const { perPoint } = app.reading.result.scale;
  const fit = work.dimensions.filter((d) => d.kind === "length" && d.points.length === 2 && d.value && Math.abs(distance(...d.points) * perPoint / d.value - 1) < 0.01);
  const long = fit.reduce((a, b) => (a && distance(...a.points) >= distance(...b.points) ? a : b), null);
  if (long) work.drawing.scale = { from: long.points[0], to: long.points[1], distance: long.value, text: long.text };
  else useFactor(work, perPoint);
}

// The scale as a number: a level line of a round length on the page.
function useFactor(work, perPoint) {
  const { width, height } = work.drawing.page;
  const [from, to] = [[Math.round(width * 10) / 100, Math.round(height * 50) / 100], [Math.round(width * 90) / 100, Math.round(height * 50) / 100]];
  const text = plain(distance(from, to) * perPoint, 5);
  work.drawing.scale = { from, to, distance: Number(text), text };
}

const plural = (n, one, many = `${one}s`) => `${n} ${n === 1 ? one : many}`;
const PLAIN = {
  scan: "This page is a scan or a picture: it holds no text that a program can read. Nothing was read by itself. Mark the sizes by hand, as below.",
  picture: "This is a picture: it holds no text that a program can read. Nothing was read by itself. Mark the sizes by hand, as below.",
  "no text": "The letters of this PDF are drawn as lines, so there is no text that this page can read. Nothing was read by itself. Mark the sizes by hand, as below.",
  "too much": "This page holds far more lines or text than a drawing of one part, so it was not read. Mark the sizes by hand, as below.",
  failed: "This page could not be read by itself. Mark the sizes by hand, as below.",
};

// The words over step 1, and the answers that the person can give: [text, unit, buttons].
function question({ result }) {
  if (PLAIN[result.state]) return [PLAIN[result.state], []];
  const { state, said, fit, of, unit, perPoint } = result.scale;
  const n = result.sizes.length;
  if (!n) return ["This page has text, but no size was found in it. Mark the sizes by hand, as below.", []];
  const loose = result.sizes.filter((s) => s.kind !== "note" && !s.points.length).length;
  const begin = `${plural(n, "size or note", "sizes and notes")} read from the text of this PDF${loose ? `, ${loose} of them not joined to a line` : ""}. None is confirmed: you do that in step 2.`;
  const lines = `${fit} of ${plural(of, "length")}`;
  const paper = perPoint && unit ? ` (1 ${unit} on the paper is ${plain((perPoint * 72) / (unit === "mm" ? 25.4 : 1), 3)} ${unit} of the part)` : "";
  if (app.work.drawing.scale) return [`${begin} ${state === "agree" ? `The title block says ${said.text} and ${WORDS[unit]}, and ${lines} fit that: the scale is set.` : "The scale is set."}`, []];
  if (state === "unit") return [`${begin} The title block says ${said.text}, but no unit was found. ${lines} fit when the drawing is in ${WORDS[unit]}. Is it?`, [["lines", `Yes, it is in ${WORDS[unit]}`]]];
  if (state === "differ") return [`${begin} The title block says ${said.text}, but ${lines} say something else${paper}. Perhaps the page was printed larger or smaller. Which one is right?`, [["lines", "The lengths are right"], ["words", `The title block is right: ${said.text}`]]];
  if (state === "lines") return [`${begin} No scale was found in the title block. ${lines} agree with each other${paper}. Set the scale from them?`, [["lines", "Yes, from the lengths"]]];
  if (state === "words") return [`${begin} The title block says ${said.text}, but no line could check it. Use it?`, [["words", `Yes, use ${said.text}`]]];
  return [`${begin} No scale was found: mark a known length below.`, []];
}

export function showReading() {
  const { reading } = app;
  $("reading").hidden = !reading;
  if (!reading) return;
  const [text, answers] = question(reading);
  $("reading-text").textContent = text;
  $("by-hand").hidden = !app.work.dimensions.some((d) => d.read_by.who === "reader" && !d.confirmed);
  for (const id of ["lines", "words"]) {
    const found = answers.find(([a]) => a === id);
    $(`use-${id}`).hidden = !found;
    $(`use-${id}`).textContent = found?.[1] ?? "";
  }
}

// Sets the scale as the person chose. Returns false when the unit is still missing.
function use(which) {
  const { work, reading } = app;
  const { scale } = reading.result;
  if (scale.state === "unit") setUnit(work, scale.unit);
  const { unit } = work.drawing;
  if (!unit) return false;
  const { said } = scale;
  if (which === "lines") useLines(work);
  else useFactor(work, (((unit === "inch" ? 1 : 25.4) / 72) * said.to) / said.of);
  return true;
}

// The list in three parts: what needs a look, what fits, what is confirmed. null: all was marked by hand.
export function parts(dimensions, drawing) {
  if (!dimensions.some((d) => d.read_by.who === "reader")) return null;
  const [look, fit, done] = [[], [], []];
  dimensions.forEach((d, i) => {
    const open = isOpen(flags(d, drawing));
    if (!open) done.push([d, i]);
    else if (mayConfirm(d, drawing) || (d.kind === "note" && !d.doubtful && !d.confirmed)) fit.push([d, i]);
    else look.push([d, i]);
  });
  return [["Look at these first", look], ["These fit or are notes, and are not confirmed yet", fit], ["Confirmed", done]].filter(([, list]) => list.length);
}

// A proposal that fits its lines, is sure enough, and has nothing else open.
export const mayConfirm = (d, drawing) => !d.confirmed && d.read_by.who === "reader" && d.confidence >= SURE && !d.doubtful && d.name !== REFERENCE && agrees(d, drawing) === true
  && flags(d, drawing).every(({ flag }) => ["unconfirmed", "corrected"].includes(flag));

export function showConfirm() {
  const n = app.work.dimensions.filter((d) => mayConfirm(d, app.work.drawing)).length;
  $("confirm-all").hidden = !n;
  $("confirm-all").textContent = n === 1 ? "Confirm the one that fits" : `Confirm all ${n} that fit`;
}

async function confirmAll(shown) {
  const { dimensions, drawing } = app.work;
  const list = dimensions.filter((d) => mayConfirm(d, drawing));
  const values = list.map((d) => `${dimensions.indexOf(d) + 1}: ${d.count > 1 ? `${d.count} x ` : ""}${showValue(d).replace(unitSign(d.unit), "")}`).join(", ");
  app.stage.fit();
  if (!(await ask(`Have you looked at these ${list.length} on the drawing? They fit their lines, but a number can fit and still belong to another place. ${values}`, "Yes, they are right"))) return;
  for (const d of list) d.confirmed = true;
  shown();
  say(`${plural(list.length, "size")} confirmed. ${dimensions.some((d) => !d.confirmed) ? "Now look at the others one by one." : "All are confirmed."}`);
}

const WHY = { second: "The same size in another unit", frame: "Tolerance frames", title: "Title block", scale: "Scales", letter: "Letters and item numbers", finish: "Surface signs", note: "Notes and words", table: "Tables", zone: "Edge of the sheet", strange: "Text that cannot be read" };

// The texts that were not taken as sizes, by their reason; a press shows the place.
export function showOthers() {
  const others = app.reading?.result.others ?? [];
  $("others").hidden = !others.length;
  $("others-title").textContent = `Not taken as sizes: ${plural(others.length, "text")}`;
  $("take").hidden = true;
  $("others-list").replaceChildren(...Object.entries(WHY).flatMap(([why, title]) => {
    const list = others.filter((o) => o.why === why);
    if (!list.length) return [];
    const head = document.createElement("h4");
    head.textContent = title;
    const box = document.createElement("div");
    box.className = "texts";
    box.append(...list.map((o) => {
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = o.text.length > 80 ? `${o.text.slice(0, 80)}...` : o.text;
      b.onclick = () => showOther(o, b);
      return b;
    }));
    return [head, box];
  }));
}

let chosen = null;
function showOther(other, button) {
  chosen = other;
  for (const b of $("others-list").querySelectorAll("[aria-pressed]")) b.removeAttribute("aria-pressed");
  button.setAttribute("aria-pressed", "true");
  app.stage.set({ spot: other.box });
  app.stage.reveal(other.box);
  $("take").hidden = !/\d/.test(other.text);
  button.after($("take"));
  say("This text is marked on the drawing.");
}

// Takes all proposals away that nobody has confirmed, with the scale and the turn that came with them.
async function byHand(shown) {
  const { work, reading } = app;
  const changed = isChanged();
  if (changed && !(await ask("Take away all proposals that you have not confirmed? What you have confirmed or marked yourself stays.", "Take them away"))) return;
  work.dimensions = work.dimensions.filter((d) => d.confirmed || d.read_by.who !== "reader");
  if (!changed) {
    Object.assign(work.drawing, { ...reading.before, scale: null });
    work.drawing.title_block.scale = null;
    app.saved = write(work);
  }
  app.reading = null;
  shown();
}

// on: {scale(): step 1 has changed, list(): step 2 has changed, hand(): begins again by hand, take(text)}.
export function startProposals(on) {
  for (const which of ["lines", "words"]) {
    $(`use-${which}`).onclick = () => {
      if (!use(which)) {
        say("First choose millimeters or inches below.", true);
        return document.querySelector('input[name="unit"]').focus();
      }
      on.scale();
      say("The scale is set.");
      return $("to-2").focus();
    };
  }
  $("by-hand").onclick = () => byHand(on.hand);
  $("confirm-all").onclick = () => confirmAll(on.list);
  $("take").onclick = () => on.take(chosen.text);
}
