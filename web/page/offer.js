// Offers a number for what was measured (#32): the one that the page read at the marked place, with all that stands
// beside it, or else another one that is clearly near. A wrong offer is worse than none, so what is in doubt is not
// offered. It is only a question: nothing stands in a field before the person presses it. Original code.

import { angle, circle, distance } from "./geometry.js";
import { agrees, HAND, margin, measure, perPage } from "./judge.js";
import { wordsOf } from "./proposals.js";
import { ALONE, UNFIT } from "./read.js";
import { parseValue, plain, showTolerance, unitSign } from "./values.js";
import { $, app } from "./work.js";

const NEAR = 0.4; // to a whole number of millimeters or degrees: 7.5 is near none
const CLEAR = 0.2; // of a step between two fractions of an inch: 1 1/32 is no 1 and no 1 1/16
const DEGREES = 2; // with short sides a hand is wrong by more, and then no angle is near
const TURN = 5; // degrees between a side that was pressed and the one that was read
const BESIDE = 0.1; // of the page's longer side: farther from its dimension line than this it is another feature or view

const minus = (p, q) => [p[0] - q[0], p[1] - q[1]];
const middle = (points) => [0, 1].map((i) => points.reduce((sum, p) => sum + p[i], 0) / points.length);
const either = (f, [a, b], [p, q]) => Math.min(Math.max(f(a, p), f(b, q)), Math.max(f(a, q), f(b, p)));

// How far the marks are from the line, the circle or the angle that a size was read at, in points; Infinity: another place.
function apart(d, s, reach) {
  if (!s.points?.length || (d.kind === "angle") !== (s.kind === "angle")) return Infinity;
  if (d.kind === "angle") {
    const [[c, ...sides], [o, ...others]] = [d.points, s.points];
    const turn = either((a, p) => angle([0, 0], minus(a, c), minus(p, o)), sides, others);
    return turn <= TURN && distance(c, o) <= reach ? distance(c, o) : Infinity;
  }
  let [off, most] = [Infinity, reach];
  if (s.kind !== "length") {
    const c = circle(...s.points);
    if (!c) return Infinity;
    off = Math.max(...d.points.map((p) => Math.abs(distance(p, c.centre) - c.radius)));
    if (d.kind === "length") off = Math.max(off, distance(middle(d.points), c.centre)); // straight across it
    most = Math.min(reach, Math.max(1.5, 0.15 * c.radius));
  } else if (d.kind === "length") off = either(distance, d.points, s.points);
  return off <= most ? off : Infinity;
}

// The same for a length between the same ends, but beside its dimension line: the edge of the part that it measures.
function besideLine(d, s, reach) {
  if (d.kind !== "length" || s.kind !== "length" || !s.points?.length) return Infinity;
  const [a, b] = s.points;
  const long = distance(a, b);
  const [u, v] = minus(b, a).map((x) => x / long);
  const [p, q] = d.points.map((x) => minus(x, a)).map(([x, y]) => [x * u + y * v, y * u - x * v]);
  return either((x, y) => Math.abs(x - y), [p[0], q[0]], [0, long]) <= reach && Math.abs(p[1] - q[1]) <= reach ? Math.abs(p[1]) : Infinity;
}

// Those of the list that are nearest by `far`, and as near.
function nearest(list, far) {
  const all = list.map((s) => [s, far(s)]);
  const best = Math.min(...all.map(([, n]) => n));
  return best < Infinity ? all.filter(([, n]) => n <= best + 0.3).map(([s]) => s) : [];
}

function fraction(n, parts) {
  let [top, bottom] = [Math.round(n * parts), parts];
  while (bottom > 1 && top % 2 === 0) [top, bottom] = [top / 2, bottom / 2];
  const whole = Math.floor(top / bottom);
  return [whole || null, bottom > 1 ? `${top % bottom}/${bottom}` : null].filter(Boolean).join(" ");
}

// The usual number that is clearly the nearest: {text, value} or null.
function roundOf({ kind, points }, m, off, drawing) {
  const at = (n, text = String(n)) => (n > 0 ? { text, value: n } : null);
  if (kind === "angle" || drawing.unit !== "inch") {
    const whole = Math.round(m);
    return Math.abs(whole - m) <= Math.min(NEAR, off) && (kind !== "angle" || off <= DEGREES) ? at(whole) : null;
  }
  // How far a hand can be off here: at the marks, and at the ends of the known length, which counts more for a longer size.
  const { page, scale } = drawing;
  const hand = HAND * Math.max(page.width, page.height) * perPage(drawing) * ((kind === "diameter" ? 2 : 1) + m / scale.distance);
  // Sixty-fourths only when a hand cannot reach the next one; when it is off by more than two sixteenths, nothing.
  const parts = hand <= 1 / 128 ? 64 : hand <= 2 / 16 ? 16 : 0;
  const value = Math.round(m * parts) / parts;
  return parts && Math.abs(value - m) <= CLEAR / parts ? at(value, fraction(value, parts)) : null;
}

const NONE = { tolerance: "", count: 1, words: null, role: "", hints: [] };
const roleOf = (s) => (s.reference ? "reference" : s.basic ? "basic" : "");
const allOf = (s) => ({ tolerance: showTolerance(s.tolerance), count: s.count ?? 1, words: wordsOf(s), role: roleOf(s), hints: (s.hints ?? []).filter((h) => h !== ALONE && h !== UNFIT) });

// null, or {text, measured, fits, where, tolerance, count, words, role, hints, there}. where: "own" (it was read at this place),
// "beside" (at a line close by with the same ends), "free" (it stands at no line), "other" (at another line: `there` is
// what stands beside it, and is not for this size) or "round". `reading`: what the page read (read.js), or null.
export function offerFor(d, drawing, reading) {
  const m = measure(d, drawing);
  if (!m) return null;
  const { kind, points } = d;
  const reach = 2 * HAND * Math.max(drawing.page.width, drawing.page.height);
  // Read again in the unit that the drawing has now.
  const sizes = (reading?.sizes ?? []).filter((s) => s.kind !== "note").map((s) => ({ ...s, value: s.text === null ? undefined : parseValue(s.text, s.kind, drawing.unit).value }));
  const away = ({ value }) => Math.min(Math.abs(value - m), kind === "angle" ? Math.abs(360 - m - value) : Infinity);
  const fits = (s) => s.value !== undefined && agrees({ ...d, value: s.value }, drawing) === true;
  const offer = (s, where, more) => ({ ...NONE, text: s.text, value: s.value, measured: m, fits: true, where, ...more });

  // The number of this very place. When it does not fit, it is still the only one that is offered.
  const own = nearest(sizes, (s) => apart(d, s, reach));
  const mine = own.filter((s) => s.kind === kind);
  const [right] = mine.filter(fits).sort((a, b) => away(a) - away(b));
  if (right) return offer(right, "own", allOf(right));
  if (mine.length === 1 && mine[0].value !== undefined) return offer(mine[0], "own", { ...allOf(mine[0]), fits: false });
  if (own.length) return null;

  // Sizes with the same ends. When they do not all say the same, the page cannot know which one is meant.
  const spans = sizes.filter((s) => besideLine(d, s, reach) < Infinity);
  if (spans.length) {
      const says = (s) => JSON.stringify([s.value, showTolerance(s.tolerance), s.count, wordsOf(s), roleOf(s)]);
    if (!spans.every((s) => fits(s) && says(s) === says(spans[0]))) return null;
    const [near] = nearest(spans, (s) => besideLine(d, s, reach));
    const close = besideLine(d, near, reach) <= BESIDE * Math.max(drawing.page.width, drawing.page.height);
    return close ? offer(near, "beside", allOf(near)) : offer(near, "other", { there: allOf(near) });
  }

  const off = margin({ kind, points, value: m }, drawing);
  const most = kind === "angle" ? Math.min(DEGREES, off) : off;
  const free = [
    ...sizes.filter((s) => s.kind === kind && !s.points?.length),
    ...(reading?.others ?? []).filter(({ why }) => why === "note").map(({ text, box }) => ({ text, value: parseValue(text, kind, drawing.unit).value, at: box[0] })),
  ].filter(({ value }) => value !== undefined && Math.abs(value - m) <= most);
  // Of several numbers that fit, the one that stands nearest to the marks.
  const to = middle(points);
  free.sort((a, b) => distance(a.at, to) - distance(b.at, to));
  if (free.length) return offer(free[0], "free", allOf(free[0]));

  // The number of another line: only when it is as near as a round one has to be, and no round one is nearer.
  const round = roundOf(d, m, off, drawing);
  const clear = Math.min(most, kind !== "angle" && drawing.unit === "inch" ? CLEAR / 16 : NEAR);
  const straight = ({ value }) => Math.abs(value - m);
  const [other] = sizes.filter((s) => s.kind === kind && s.points?.length && straight(s) <= clear).sort((a, b) => straight(a) - straight(b));
  if (other && (!round || straight(other) <= straight(round) + 1e-9)) return offer(other, "other", { there: allOf(other) });
  return round && offer(round, "round");
}

const beside = ({ tolerance, count, words }, number = "") => [count > 1 && `${count} x`, number, tolerance, words && `(${words})`].filter(Boolean).join(" ");

// The words for an offer: {button, note}; the note is "" when there is nothing more to say. `scan`: it was read from one.
export function offerWords(found, kind, unit, scan = false) {
  const sign = unitSign(kind === "angle" ? "degree" : unit);
  const said = /^[\d.,/ ]+$/.test(found.text) ? `${found.text}${sign}` : found.text;
  const measured = `${plain(found.measured, 2)}${sign}`;
  const all = beside(found, said);
  let button = `${measured} measured: ${all}?`;
  if (!found.fits) button = `${measured} measured, but the drawing says ${all} here. Take ${said}?`;
  else if (kind === "angle" && Math.abs(found.value - found.measured) > Math.abs(360 - found.value - found.measured)) button = `${measured} measured, ${all} the long way round. Take ${said}?`;
  else if (measured === all) button = `${all} measured. Take it?`;
  const notes = found.hints.length ? [`The page read this number and says: ${found.hints.join(" ")}`] : [];
  if (scan && found.where !== "round") notes.push("This number was read from a scan and can be wrong: compare it with the drawing.");
  if (found.where === "beside") notes.push("This number was read at a line beside your marks, with the same ends. Look whether it is for this size.");
  if (found.where === "free") notes.push("This number was read on the drawing, but it stands at no line. Look whether it belongs here.");
  if (found.there) {
    const its = beside(found.there);
    notes.push(`This number was read at another line of the drawing${its ? `, and beside it ${its}. Only the number is offered` : ""}.`);
  }
  return { button, note: notes.join(" ") };
}

let taken = ""; // the marks and the number of the offer that was pressed: its note stays while they do
let given = {}; // what the last offer put into the fields beside the number

// A form was opened. `read`: what stands beside its number was read and is not confirmed, so it goes with that number, as
// what an offer has put there. Else it is the person's.
export function newOffers(read) {
  [taken, given] = ["", read ? Object.fromEntries(["tolerance", "count", "words", "role"].map((id) => [id, $(id).value.trim()])) : {}];
}

// Puts what stands beside the number into the fields. What the person has typed there stays; what an offer before this
// one has put there goes, for it belongs to another number.
function fill({ tolerance, count, words, role }) {
  for (const [id, now, none] of [["tolerance", tolerance, ""], ["count", String(count), "1"], ["words", words ?? "", ""], ["role", role, ""]]) {
    const old = $(id).value.trim();
    if (old !== none && old !== given[id]) continue;
    $(id).value = now;
    given[id] = now;
  }
  if (tolerance || count > 1 || role) $("more").open = true;
}

// Shows the offer for the form's dimension while its field is empty, and then says whether there is one.
export function showOffer(d) {
  const { drawing } = app.work;
  const [button, note] = [$("offer"), $("offer-note")];
  const now = () => JSON.stringify([d.points, $("value").value]);
  const empty = !$("value").value.trim();
  const found = d.kind === "note" || !empty ? null : offerFor(d, drawing, app.reading?.result);
  button.hidden = !found;
  button.textContent = "";
  if (!found) {
    if (empty || now() !== taken) note.textContent = "";
    note.hidden = !note.textContent;
    return false;
  }
  const words = offerWords(found, d.kind, drawing.unit, app.reading?.result.scan);
  button.textContent = words.button;
  note.textContent = words.note;
  note.hidden = !words.note;
  button.onclick = () => {
    fill(found);
    $("value").value = found.text;
    taken = now();
    $("value").dispatchEvent(new Event("input"));
    $("add").focus({ preventScroll: true });
  };
  return true;
}
