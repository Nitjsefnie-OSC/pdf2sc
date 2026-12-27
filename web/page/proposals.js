// What the page read by itself (#6): it goes into the list as proposals, and unit and scale are filled in and said (#30).
// Only when title block and lines say two different scales the person is asked, and for a scan always. Nothing is
// confirmed here without a press of the person. Original code.

import { write } from "./check.js";
import { distance } from "./geometry.js";
import { agrees, flags, isOpen, perPage } from "./judge.js";
import { ALONE, UNFIT } from "./read.js";
import { HARMLESS, together } from "./read-words.js";
import { askScan, limits, quarterOf } from "./scan-page.js";
import { firstUnit, overall, WORDS } from "./unit.js";
import { plain, showCount, showTolerance, showValue, unitSign } from "./values.js";
import { $, app, ask, isChanged, say } from "./work.js";

export const SURE = 0.8; // below this a proposal is not confirmed together with others
const REFERENCE = "for reference";
const LENGTHS = ["length", "diameter", "radius"];
const MOST = 2000; // dimensions in one file (docs/format.md)

// What stands beside a number and is not in its value stays with it as its name: THRU, H7, "for reference, TYP".
export function nameOf({ reference, words }) {
  const name = together(reference && REFERENCE, words);
  return name && [...name].length > 80 ? `${[...name].slice(0, 77).join("")}...` : name;
}

// app.reading: {result, hints: Map(id -> [text]), places: Map(id -> four corners), looks: Set(id) of the sizes that
// need a look of their own, absent: sizes that are read here but not in a saved work, over, before}, or null.
// pieces: Map(id -> the piece of a scan where it stands). `fresh`: a new work. A saved one holds what the person kept, and
// gets nothing added. `other`: the drawing as it was on the page before. `kept`: the reading before this one, when a scan
// was turned by hand and is read again (scan-again.js).
export function propose(work, result, fresh = true, other = undefined, kept = null) {
  const { drawing, dimensions } = work;
  const hints = new Map();
  const places = new Map();
  const before = { turn: drawing.turn };
  const looks = new Set();
  const absent = [];
  const pieces = new Map();
  const made = new Map(); // id -> the proposal as it was made
  // quarter: which way up a scan was read; null: it was not.
  app.reading = { result, hints, places, pieces, looks, absent, made, over: 0, before, quarter: result.scan && result.none !== "way" ? quarterOf(result.turn) : null };
  app.result = result;
  if (kept) giveUnit(work, result, drawing.unit_from === "person" ? drawing : undefined);
  else if (fresh) giveUnit(work, result, other);
  if (result.state !== "read") return;
  // What stays from the reading before keeps its place, and is not proposed a second time.
  const stays = kept ? dimensions.map((d) => ({ d, box: kept.places.get(d.id) })) : [];
  for (const { d, box } of stays) {
    if (box) places.set(d.id, box);
    if (kept.pieces.has(d.id)) pieces.set(d.id, kept.pieces.get(d.id));
  }
  let last = Math.max(0, ...dimensions.map((d) => Number(d.id.match(/^d(\d+)$/)?.[1] ?? 0)));
  if (fresh && !kept) {
    drawing.turn = Math.round(result.turn * 100) / 100 || 0;
    if (!result.scan) drawing.title_block.scale ??= result.scale.said?.text ?? null; // from a scan only when the person takes it
  }
  for (const s of result.sizes) {
    if (stays.some(({ d, box }) => (box ? within(s.at, box) : marked(d, s, drawing.page)))) continue;
    const old = dimensions.find((d) => d.read_by.who === "reader" && same(d, s) && !hints.has(d.id));
    if (!old && !fresh) {
      if (!dimensions.some((d) => d.read_by.who === "person" && d.kind === s.kind && d.value === s.value)) absent.push({ why: "absent", text: [s.text, s.words].filter(Boolean).join(" "), box: s.box });
      continue;
    }
    const d = old ?? {
      id: `d${last + 1}`,
      kind: s.kind,
      about: s.about,
      name: s.kind === "note" ? null : nameOf(s),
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
      if (dimensions.length >= MOST) {
        app.reading.over += 1;
        continue;
      }
      app.reading.first = true;
      dimensions.push(d);
      last += 1;
      made.set(d.id, JSON.stringify(d));
    }
    const other = old && !old.confirmed ? unlike(old, s) : null;
    hints.set(d.id, other ? [other, ...s.hints] : s.hints);
    places.set(d.id, s.box);
    if (s.crop) pieces.set(d.id, s.crop);
    if (s.look || other) looks.add(d.id);
  }
  if (!fresh || result.scan || !result.sizes.length) return; // the scale of a scan is asked (scan-page.js)
  // Not when title block and lengths say two different things: only the person knows which is right.
  if (["agree", "unit", "lines"].includes(result.scale.state)) useLines(work);
  else if (result.scale.state === "words") drawing.scale = wordsScale(drawing);
}

// What an open proposal of a saved work says and the drawing, read again now, does not; null when both say the same.
function unlike(d, s) {
  const now = { ...d, text: s.text, value: s.value, tolerance: s.value === null ? null : s.tolerance, count: s.count, name: d.kind === "note" ? d.name : nameOf(s) };
  const [saved, read] = [d, now].map((x) => JSON.stringify([x.text, x.value, x.tolerance && [x.tolerance.upper, x.tolerance.lower], x.count, x.name]));
  return saved === read ? null : `Your saved work says ${inFull(d)} here, but the page now reads ${inFull(now)} on the drawing. Which one is right?`;
}

const same = (d, s) => d.kind === s.kind && d.points.length === s.points.length && (d.points.length ? d.points.every((p, i) => distance(p, s.points[i]) < 0.1) : (d.corrected_from?.text ?? d.text) === s.text);

// Has the person marked this size already: the same number at the same place? Another one like it is still proposed.
const centre = (points) => [0, 1].map((i) => points.reduce((n, p) => n + p[i], 0) / points.length);
const marked = (d, s, page) => d.kind === s.kind && d.value === s.value && d.points.length > 0 && s.points.length > 0 && distance(centre(d.points), centre(s.points)) < 0.02 * Math.max(page.width, page.height);

// Is the point inside the box around these corners?
const within = ([x, y], box) => [[x, 0], [y, 1]].every(([v, i]) => v >= Math.min(...box.map((p) => p[i])) && v <= Math.max(...box.map((p) => p[i])));

// The numbers stay, only their unit is another one. A scale that was worked out from the title block (1:2) is no number
// of the drawing: it is worked out again.
export function setUnit(work, unit) {
  const { drawing } = work;
  const again = isWordsScale(drawing) && { from: drawing.scale.from, to: drawing.scale.to };
  drawing.unit = unit;
  if (again) drawing.scale = { ...wordsScale(drawing), ...again };
  for (const d of work.dimensions) if (LENGTHS.includes(d.kind)) d.unit = unit;
}

// The unit that is filled in, for a new work or an old one that was saved without a unit.
export function giveUnit(work, result, other) {
  const { unit, unit_from } = firstUnit(result, other);
  app.result = result;
  setUnit(work, unit);
  if (unit_from) work.drawing.unit_from = unit_from;
  else delete work.drawing.unit_from; // from an older file: nobody knows
}

// The scale from the lines: the longest length that fits the others becomes the known length.
function useLines(work) {
  const { perPoint } = app.reading.result.scale;
  const fit = work.dimensions.filter((d) => d.kind === "length" && d.points.length === 2 && d.value && Math.abs(distance(...d.points) * perPoint / d.value - 1) < 0.01);
  const long = fit.reduce((a, b) => (a && distance(...a.points) >= distance(...b.points) ? a : b), null);
  if (long) work.drawing.scale = { from: long.points[0], to: long.points[1], distance: long.value, text: long.text };
  else work.drawing.scale = factorScale(work.drawing, perPoint);
}

export const endsOf = ({ scale }) => scale && JSON.stringify([scale.from, scale.to]);

// The scale as a number: a level line over most of the page. Its length stands nowhere on the drawing.
const across = ({ page: { width, height } }) => [10, 90].map((part) => [Math.round(width * part) / 100, Math.round(height * 50) / 100]);
function factorScale(drawing, perPoint) {
  const [from, to] = across(drawing);
  const text = plain(distance(from, to) * perPoint, 5);
  return { from, to, distance: Number(text), text };
}

// The scale that the title block says, in the unit of the drawing; null when it says none.
function wordsScale(drawing) {
  const said = app.result?.scale.said;
  return said ? factorScale(drawing, (((drawing.unit === "inch" ? 1 : 25.4) / 72) * said.to) / said.of) : null;
}

// Is it a line of factorScale? Also when the person has moved one of its ends: nobody read or typed its number.
function isMade(drawing) {
  const { scale } = drawing;
  if (!scale) return false;
  const [from, to] = across(drawing);
  return distance(scale.from, from) < 0.01 || distance(scale.to, to) < 0.01;
}
const isWordsScale = (drawing) => isMade(drawing) && drawing.scale.text === wordsScale(drawing)?.text;
const asWords = (drawing) => isWordsScale(drawing) && Math.abs(perPage(drawing) / perPage({ scale: wordsScale(drawing) }) - 1) < 1e-4;

// The largest size of the work, in both units (unit.js). The known length is one too, when there is no other; but not one that
// the page worked out itself.
export function largest({ drawing, dimensions }) {
  const { scale } = drawing;
  const known = scale && !isMade(drawing) ? [{ kind: "length", value: scale.distance, points: [scale.from, scale.to] }] : [];
  return overall(dimensions, drawing) || overall(known, drawing);
}

const plural = (n, one, many = `${one}s`) => `${n} ${n === 1 ? one : many}`;
const PLAIN = {
  scan: "This page is a scan or a picture: it holds no text that a program can read. Nothing was read by itself. Mark the sizes by hand, as below.",
  picture: "This is a picture: it holds no text that a program can read. Nothing was read by itself. Mark the sizes by hand, as below.",
  "no text": "The letters of this PDF are drawn as lines, so there is no text that this page can read. Nothing was read by itself. Mark the sizes by hand, as below.",
  "too much": "This page holds far more lines or text than a drawing of one part, so it was not read. Mark the sizes by hand, as below.",
  failed: "This page could not be read by itself. Mark the sizes by hand, as below.",
};

const confirmed = (list) => {
  const n = list.filter((d) => d.confirmed).length;
  if (!n) return "None is confirmed: you do that in step 2.";
  if (n === 1 && list.length === 1) return "The one in your list is confirmed.";
  return n === list.length ? `All ${n} in your list are confirmed.` : `${n} of the ${list.length} in your list ${n === 1 ? "is" : "are"} confirmed: look at the others in step 2.`;
};

// The texts of the drawing that are in no size: the same number in each step, in sight without opening the list.
export const leftOut = () => (app.reading?.result.others ?? []).filter(({ why }) => why !== "line");
const leftWords = (n) => `${plural(n, "text")} of the drawing ${n === 1 ? "was" : "were"} not taken as ${n === 1 ? "a size" : "sizes"}`;

// What the person should know besides: one line for each.
function more({ result, absent, over }) {
  const { number, of } = app.work.drawing.page;
  const out = [...limits(result), ...(result.tell ?? [])];
  const left = leftOut();
  const by = Object.entries(WHY).map(([why, title]) => [title.toLowerCase(), left.filter((o) => o.why === why).length]).filter(([, n]) => n);
  if (left.length) out.unshift(`${leftWords(left.length)}: ${by.map(([title, n]) => `${title} ${n}`).join(", ")}. They stand below the list in step 2.`);
  if (of > 1) out.push(`This PDF has ${of} pages. Only page ${number} was read.`);
  if (over) out.push(`${over} sizes are not in the list: a work holds at most ${MOST}.`);
  if (absent.length) out.push(`${plural(absent.length, "size or note", "sizes and notes")} of this drawing ${absent.length === 1 ? "is" : "are"} not in your saved work: deleted by you, or read in another way. They stand below the list in step 2.`);
  return out;
}

// The words over step 1, and the answers that the person can give: [text, unit, buttons].
function question({ result }) {
  if (PLAIN[result.state]) return [PLAIN[result.state], []];
  const { state, said, fit, of, unit, perPoint } = result.scale;
  const n = result.sizes.length;
  if (!n && !result.scan) return ["This page has text, but no size was found in it. Mark the sizes by hand, as below.", []];
  const loose = result.sizes.filter((s) => s.kind !== "note" && !s.points.length).length;
  const begin = `${plural(n, "size or note", "sizes and notes")} read from ${result.scan ? "this scan" : "the text of this PDF"}${loose ? `, ${loose} of them not joined to a line` : ""}. ${confirmed(app.work.dimensions)}`;
  const lines = `${fit} of ${plural(of, "length")}`;
  const paper = perPoint && unit ? ` (1 ${unit} on the paper is ${plain((perPoint * 72) / (unit === "mm" ? 25.4 : 1), 3)} ${unit} of the part)` : "";
  if (result.scan) return askScan({ result }, begin, app.work.drawing.page.unit === "pt" ? paper : "");
  const { drawing } = app.work;
  if (drawing.scale) {
    // The scale in the work can be the person's own, and another one than what was read.
    const same = perPoint && Math.abs(perPage(drawing) / perPoint - 1) < 0.02;
    if (perPoint && !same) return [`${begin} The scale that is set is not the one that ${lines} of this drawing say${paper}. Look at it below.`, []];
    const wrong = "If that is wrong, mark a known length below.";
    const how = {
      agree: () => `The title block says ${said.text} and ${WORDS[unit]}, and ${lines} fit that: the scale is set.`,
      unit: () => `The title block says ${said.text}, and ${lines} fit that in ${WORDS[unit]}: the scale is set.`,
      lines: () => `No scale was found in the title block, but ${lines} agree with each other${paper}: the scale is set to fit them. ${wrong}`,
      words: () => (asWords(drawing) ? `The scale is set as the title block says: ${said.text}. No line could check it. ${wrong}` : "The scale is set."),
    }[state];
    return [`${begin} ${how?.() ?? "The scale is set."}`, []];
  }
  if (state === "unit") return [`${begin} The title block says ${said.text}. ${lines} fit that only when the drawing is in ${WORDS[unit]}. Is it?`, [["lines", `Yes, it is in ${WORDS[unit]}`]]];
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
  $("reading-more").replaceChildren(...more(reading).map((line) => {
    const li = document.createElement("li");
    li.textContent = line;
    return li;
  }));
  $("reading-more").hidden = !$("reading-more").children.length;
  $("by-hand").hidden = !app.work.dimensions.some((d) => d.read_by.who === "reader" && !d.confirmed);
  for (const id of ["lines", "words"]) {
    const found = answers.find(([a]) => a === id);
    $(`use-${id}`).hidden = !found;
    $(`use-${id}`).textContent = found?.[1] ?? "";
  }
}

// Sets the scale as the person chose.
function use(which) {
  const { work, reading } = app;
  const { scale } = reading.result;
  // For a scan the button names the unit that is chosen, and changes nothing about it.
  if (scale.state === "unit" && !reading.result.scan) {
    setUnit(work, scale.unit);
    work.drawing.unit_from = "person";
  }
  if (which === "lines") useLines(work);
  else work.drawing.scale = wordsScale(work.drawing);
  if (reading.result.scan && which === "words") work.drawing.title_block.scale ??= scale.said.text;
  reading.scale = endsOf(work.drawing); // when it still has these ends, it came from the reading
}

// The list in three parts: what needs a look, what fits, what is confirmed. null: all was marked by hand.
export function parts(dimensions, drawing) {
  if (!dimensions.some((d) => d.read_by.who === "reader")) return null;
  const [look, fit, done] = [[], [], []];
  dimensions.forEach((d, i) => {
    const open = isOpen(flags(d, drawing));
    if (!open) done.push([d, i]);
    else if (mayConfirm(d, drawing) || (d.kind === "note" && !d.doubtful && !d.confirmed && !app.reading?.looks.has(d.id))) fit.push([d, i]);
    else look.push([d, i]);
  });
  return [["Look at these first", look], ["These fit or are notes, and are not confirmed yet", fit], ["Confirmed", done]].filter(([, list]) => list.length);
}

// A proposal that fits its lines, is sure enough, and has nothing else open: no word beside it that can change what
// it means, and no hint that asks for a look. What the page has not read again now is not offered either.
export const mayConfirm = (d, drawing) => !d.confirmed && d.read_by.who === "reader" && d.confidence >= SURE && !d.doubtful && (!d.name || HARMLESS.test(d.name))
  && Boolean(app.reading?.hints.has(d.id)) && !app.reading.looks.has(d.id) && agrees(d, drawing) === true
  && flags(d, drawing).every(({ flag }) => ["unconfirmed", "corrected"].includes(flag));

// Why the page doubts a proposal, for its row; without what the row says already (judge.js).
export const hintsOf = (d) => (d.read_by.who === "reader" && !d.confirmed ? (app.reading?.hints.get(d.id) ?? []).filter((h) => h !== ALONE && h !== UNFIT) : []);

// A size with all that the list knows about it: 4 x Ø9 +0.1 0 (THRU).
const inFull = (d) => [showCount(d), showValue(d).replace(unitSign(d.unit), ""), showTolerance(d.tolerance), d.name ? `(${d.name})` : ""].filter(Boolean).join(" ");

export function showConfirm() {
  const n = app.work.dimensions.filter((d) => mayConfirm(d, app.work.drawing)).length;
  $("confirm-all").hidden = !n;
  $("confirm-all").textContent = n === 1 ? "Confirm the one that fits" : `Confirm all ${n} that fit`;
}

async function confirmAll(shown) {
  const { dimensions, drawing } = app.work;
  const list = dimensions.filter((d) => mayConfirm(d, drawing));
  const values = list.map((d) => `${dimensions.indexOf(d) + 1}: ${inFull(d)}`).join(", ");
  app.stage.fit();
  if (!(await ask(`Have you looked at these ${list.length} on the drawing? They fit their lines, but a number can fit and still belong to another place. ${values}`, "Yes, they are right"))) return;
  for (const d of list) d.confirmed = true;
  shown();
  say(`${plural(list.length, "size")} confirmed. ${dimensions.some((d) => !d.confirmed) ? "Now look at the others one by one." : "All are confirmed."}`);
}

const WHY = { tolerance: "Tolerances that belong to no size yet", line: "Dimension lines without a number", comment: "Comments, stamps and form fields", absent: "Read here, but not in your list", second: "The same size in another unit", frame: "Tolerance frames", title: "Title block", scale: "Scales", letter: "Letters and item numbers", finish: "Surface signs", note: "Notes and words", table: "Tables", zone: "Edge of the sheet", strange: "Text that cannot be read" };

// The texts that were not taken as sizes, by their reason; a press shows the place.
export function showOthers() {
  const others = [...(app.reading?.result.others ?? []), ...(app.reading?.absent ?? [])];
  $("others").hidden = !others.length;
  const left = leftOut().length;
  $("left-out").hidden = !left;
  $("left-out").textContent = left ? `${leftWords(left)}. Below the list you can see which.` : "";
  // These are not closed away: a size can be wrong without them.
  $("others").open = others.some(({ why }) => ["tolerance", "line", "comment"].includes(why));
  const more = others.length - left;
  $("others-title").textContent = `Not taken as sizes: ${plural(left, "text")}${more ? `, and ${plural(more, "other place")} to look at` : ""}`;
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
  $("take").hidden = other.why === "line" || !/\d/.test(other.text);
  button.after($("take"));
  say("This text is marked on the drawing.");
}

// Takes all proposals away that nobody has confirmed. Only from a reading that is new, that nobody has touched and
// that is in no file (app.untouched) they go without a question, with the scale and the turn that came with them.
async function byHand(shown) {
  const { work, reading } = app;
  const untouched = !isChanged() && write(work) === app.untouched;
  const n = work.dimensions.filter((d) => !d.confirmed && d.read_by.who === "reader").length;
  if (!untouched && !(await ask(`Take away the ${plural(n, "proposal")} that you have not confirmed? What you have confirmed or marked yourself stays, and so does the scale.`, "Take them away"))) return;
  work.dimensions = work.dimensions.filter((d) => d.confirmed || d.read_by.who !== "reader");
  if (untouched) {
    Object.assign(work.drawing, { ...reading.before, scale: null });
    work.drawing.title_block.scale = null;
    app.saved = write(work);
    app.untouched = app.saved;
  }
  app.reading = null;
  shown();
}

// on: {scale(): step 1 has changed, list(): step 2 has changed, hand(): begins again by hand, take(text)}.
export function startProposals(on) {
  for (const which of ["lines", "words"]) {
    $(`use-${which}`).onclick = () => {
      use(which);
      on.scale();
      say("The scale is set.");
      return $("to-2").focus();
    };
  }
  $("by-hand").onclick = () => byHand(on.hand);
  $("confirm-all").onclick = () => confirmAll(on.list);
  $("take").onclick = () => on.take(chosen.text);
}
