// The general tolerance (#56): what the drawing says for all sizes without a tolerance of their own, said at each of them,
// with the reason. When nothing stands on the drawing none is assumed: the person can choose one, and it is called assumed
// in the list, before saving and in the file (docs/decisions/56-general-tolerance.md). It never changes a size. Original code.

import { byStandard } from "./iso-tolerances.js";
import { typed } from "./read-general.js";
import { showTolerance, unitSign } from "./values.js";
import { $, app, say, stays } from "./work.js";

const UNITS = { mm: "millimeters", inch: "inches" };
// What can be assumed with one press; where each comes from: the decision file. None is chosen before.
const OFFERS = {
  mm: [["ISO 2768-m", "machined, medium"], ["ISO 2768-f", "machined, fine"], ["ISO 2768-c", "machined, coarse"], ["ISO 13920-B", "welded"]],
  inch: [[".XX ±.01 .XXX ±.005", "machined"]],
};
const WHY = {
  changes: "it stands in the list of changes",
  words: "it holds words that the page does not know",
  alone: "it is not clear what it belongs to",
  beside: "it stands close to a size, and can be for this one alone",
  empty: "no value was found for it",
  two: "the drawing also gives another value for the same sizes",
  unit: "it is not clear in which unit it is",
};
const before = { sum: "", page: 0, general: null }; // what another page of this file says
let gone = ""; // an assumed one that went with its unit

// The number of decimals as the drawing shows them: 3 for .500, 0 for 40, "fraction" for 3 7/16; null when that is not clear.
export function placesOf(text) {
  if (/[/\u2044]/.test(text)) return "fraction";
  const [number, second] = text.match(/\d+[.,]\d+|[.,]\d+|\d+/g) ?? [];
  if (!number || second || (/^[1-9]\d{0,2},\d{3}$/.test(number))) return null;
  return number.split(/[.,]/)[1]?.length ?? 0;
}

// What the drawing says, when it can be used with this unit; else null.
function said(result, unit) {
  const g = result?.general;
  return g?.state === "read" && (!g.unit || g.unit === unit) ? { from: "drawing", text: g.text, standard: g.standard, rules: g.rules } : null;
}

// For a new work only: a saved one is not changed by opening it.
export function fillGeneral({ drawing }, result) {
  gone = "";
  const found = said(result, drawing.unit);
  if (found) drawing.general_tolerance = found;
}

// The unit is another one now. What was assumed belongs to the old one, and so does a text that names it.
export function unitChanged({ drawing }) {
  const g = drawing.general_tolerance;
  if (!g || (g.from !== "assumed" && !(g.from === "drawing" && !said(app.result, drawing.unit)))) return;
  gone = g.text;
  delete drawing.general_tolerance;
}

// Another page of the same file is opened. What the person chose or typed goes along; what the page before says can be for
// another part, so it is only offered.
export function carryGeneral(old, was, work) {
  const { sha256, page, general_tolerance: g } = old.drawing;
  if (was?.general?.state === "read") Object.assign(before, { sum: sha256, page: page.number, general: was.general });
  if (filled === old && open()) filled = work; // typed and not used yet: it stays in the field
  if (!g || g.from === "drawing") return;
  if (old.drawing.unit === work.drawing.unit) work.drawing.general_tolerance = g;
  else gone = g.text;
}
const elsewhere = ({ sha256, page, unit }, result) => {
  const known = before.general && before.sum === sha256 && before.page !== page.number && result?.general?.state !== "read";
  const found = known && said(before, unit);
  return found ? { ...found, page: before.page } : null;
};

const NAME = { all: "", angle: "angles", fraction: "fractions" };
const nameOf = (r) => (r.for === "decimals" ? (r.places === null ? "decimals" : r.places ? `.${"X".repeat(r.places)}` : "whole numbers") : NAME[r.for]);

const FIT = /(?:^|[\s,(])(?:[A-Z]{1,2}|[a-z]{1,2})(?:[4-9]|1[0-6])(?![\w.])/; // H7, g6, js5
const OWN = [[/±/, "a tolerance stands beside it"], [/\b(?:MAX|MIN)\b/i, "MAX or MIN is its limit"], [/\bBSC\b|\bBASIC\b/i, "a basic size is exact"], [/\bREF\b|for reference/i, "it is only for reference"], [FIT, "a fit stands beside it"]];

// What the general tolerance is for one size: {tolerance, by} or {none: why}; null when there is nothing to say: no general
// tolerance, no value, or one of its own, which always wins.
export function toleranceOf(d, { general_tolerance: g }) {
  if (!g || d.kind === "note" || d.value === null || d.tolerance) return null;
  if (d.role === "basic") return { none: "a basic size is exact" };
  if (d.role === "reference") return { none: "it is only for reference" };
  const own = OWN.find(([test]) => test.test(d.name ?? ""));
  if (own) return { none: own[1] };
  if (g.standard) return { by: g.standard, ...byStandard(g.standard, d) };
  const pick = (what, places = null) => g.rules.find((r) => r.for === what && r.places === places);
  const give = (r) => r && { tolerance: { upper: r.upper, lower: r.lower }, by: nameOf(r) };
  if (d.kind === "angle") return give(pick("angle")) ?? { none: "none is given for angles" };
  const places = placesOf(d.text);
  if (places === null) return { none: "it is not clear how many decimals it has" };
  if (places === "fraction") return give(pick("fraction") ?? pick("all")) ?? { none: "none is given for fractions" };
  const rule = pick("decimals", places) ?? (places ? pick("decimals") : null) ?? pick("all");
  return give(rule) ?? { none: `none is given for sizes with ${places || "no"} ${places === 1 ? "decimal" : "decimals"}` };
}

// Where a text of the drawing stands is known only as long as the drawing is open.
const isRead = (g) => app.result?.general?.state === "read" && app.result.general.text === g.text;
const placeOf = (g) => (isRead(g) && app.result.general.place) || "on the drawing";

// The line below a size in the list; "" when there is nothing to say.
export function generalAt(d, drawing) {
  const found = toleranceOf(d, drawing);
  if (!found) return "";
  const asked = d.kind === "angle" && isRead(drawing.general_tolerance) ? app.result.general.angles : [];
  if (found.none && asked?.length) return `No general tolerance: the page cannot tell which one the drawing gives for this angle: ${asked.join("; ")}.`;
  if (found.none) return `No general tolerance: ${found.none}.`;
  const { general_tolerance: g } = drawing;
  const value = `${showTolerance(found.tolerance)}${unitSign(d.unit)}`;
  if (g.from === "assumed") return `ASSUMED ${value}, from ${found.by || g.text}: not on the drawing.`;
  return `General tolerance ${value}, ${found.by ? `from ${found.by} ` : ""}${placeOf(g)}.`;
}

const FROM = { drawing: "from the drawing", person: "given by you from the drawing", assumed: "ASSUMED, not on the drawing" };

// What holds for the whole drawing, in one line: for step 2 and before saving.
export function generalLine(drawing, result) {
  const { general_tolerance: g } = drawing;
  if (g) return `General tolerance, ${FROM[g.from]}: ${g.text}.`;
  if (result?.general?.state === "read") return `The drawing gives a general tolerance, and your work does not use it: ${result.general.text}.`;
  if (result?.general?.state === "doubt") return "The page is not sure about the general tolerance on the drawing. None is used.";
  if (result?.state === "read") {
    const other = elsewhere(drawing, result);
    return [`The page found no general tolerance on ${other ? "this page" : "the drawing"}. None is assumed.`, other && `Page ${other.page} says: ${other.text}.`,
      result.covered && "A picture covers a part of the page, and what stands in it is not read: look there too."].filter(Boolean).join(" ");
  }
  return "The page cannot read here whether the drawing gives a general tolerance. None is used.";
}

// A button that takes this tolerance; pressed in when it is the one of now.
function press(words, tolerance, now = null) {
  const b = document.createElement("button");
  b.type = "button";
  b.textContent = words;
  b.setAttribute("aria-pressed", String(now?.from === tolerance.from && now.text === tolerance.text));
  b.onclick = () => set(tolerance);
  return b;
}

export function showGeneral() {
  const { drawing } = app.work;
  const { result } = app;
  const { general_tolerance: g } = drawing;
  const read = result?.general?.state === "read" ? result.general : null;
  const doubt = !g && result?.general?.state === "doubt" ? result.general : null;
  const lines = [generalLine(drawing, result)];
  if (g && read && g.text !== read.text) lines.push(`But the drawing says: ${read.text}.`);
  if (!g && read?.unit && read.unit !== drawing.unit) lines.push(`It is in ${UNITS[read.unit]}, and the drawing is set to ${UNITS[drawing.unit]}.`);
  if (g && isRead(g) && read?.angles.length) lines.push(`For angles it is not clear: ${read.angles.join("; ")}.`);
  if (gone && !g) lines.push(`${gone} went away with the other unit.`);
  $("general-text").textContent = lines.join(" ");
  $("general").classList.toggle("look", !g || g.from === "assumed" || lines.length > 1);
  $("general-doubts").hidden = !doubt;
  // Of two that differ the person takes one; not while it is open in which unit they are.
  const unclear = doubt?.doubts.some(({ why }) => why === "unit") || (doubt?.unit && doubt.unit !== drawing.unit);
  $("general-doubts").replaceChildren(...(doubt?.doubts ?? []).map(({ text, why, use }) => {
    const li = document.createElement("li");
    li.textContent = `${text}: ${WHY[why]}.`;
    if (use && !unclear) li.append(" ", press("Use this one", { from: "person", text, ...use }));
    return li;
  }));
  $("general-use").hidden = !read || g?.from === "drawing" || !said(result, drawing.unit);
  $("general-none").hidden = !g;
  $("general-title").textContent = g ? "Change the general tolerance" : "Choose a general tolerance";
  const other = elsewhere(drawing, result);
  const fromPage = other ? [press(`${other.text} (page ${other.page} of this file)`, { from: "person", text: other.text, standard: other.standard, rules: other.rules }, g)] : [];
  $("general-offers").replaceChildren(...fromPage, ...(OFFERS[drawing.unit] ?? []).map(([text, what]) => press(`${text} (${what})`, { from: "assumed", text, ...typed(text, drawing.unit) }, g)));
  reset();
  $("general-choose").open = Boolean(doubt || open());
}

// The field as it stands without a word of the person: with a doubt it holds what was found, to be corrected.
let first = "";
let filled = null; // the work that it was filled for: what is typed in it stays there until it is used
const open = () => (filled === app.work && $("general-typed").value.trim() !== first.trim() ? $("general-typed").value.trim() : "");
function reset() {
  if (open()) return;
  filled = app.work;
  const { general_tolerance: g } = app.work.drawing;
  const found = app.result?.general;
  // Of two that differ none stands in the field: the person says which one counts.
  const asks = found?.state === "doubt" && !found.doubts.some(({ why }) => why === "two") ? found.text || found.doubts[0]?.text || "" : "";
  first = g ? (g.from === "drawing" ? "" : g.text) : asks;
  $("general-typed").value = first;
  $("general-stands").checked = g ? g.from === "person" : found?.state === "doubt"; // else the person says so
  $("general-error").textContent = "";
}

let shown = () => {};
function set(tolerance) {
  gone = "";
  filled = null;
  const { drawing } = app.work;
  if (tolerance) drawing.general_tolerance = tolerance;
  else delete drawing.general_tolerance;
  shown();
  $("general-choose").open = false;
  say(generalLine(drawing, app.result));
  $("general-title").focus({ preventScroll: true });
}

// For the step before saving: what is typed and not used yet.
export const notUsed = () => (open() ? ` You typed ${open().slice(0, 40)} for it in step 2, and have not used it yet.` : "");

// `on`: step 2 is shown again.
export function startGeneral(on) {
  shown = on;
  stays.push(open);
  $("general-form").onsubmit = (e) => {
    e.preventDefault();
    const text = $("general-typed").value.trim();
    const { error, ...found } = typed(text, app.work.drawing.unit);
    $("general-error").textContent = error ?? "";
    if (error) return $("general-typed").focus();
    return set({ from: $("general-stands").checked ? "person" : "assumed", text, ...found });
  };
  $("general-use").onclick = () => set(said(app.result, app.work.drawing.unit));
  $("general-none").onclick = () => set(null);
}
