// What is known about a flat outline (#31): each size is read, worked out from others with the reason, not sure, or missing,
// and there is at most one question at a time. Nothing is taken from the pixels without a word: a length that is measured in
// the picture is only offered. The person can change every value, and what the person says wins. Original code.

import { fitsLine } from "./flat-read.js";
import { netOf, pixelsOf, sameTie, shapeOf, tieOfSide } from "./flat-solve.js";
import { show, textOf } from "./flat-sum.js";

const IN_LINE = 1.2; // pixels: two edges that are drawn at one height
const decimals = (text) => text?.match(/\.(\d+)/)?.[1].length ?? 0;

// {shape, perUnit, sizes, loose, sames, thickness, unit}: what the reader found (flat.js), and what the person adds.
// A size: {id, kind, tie, mark, readings, text, value, person, seen, ...}; `seen`: the person has looked at it and agrees.
export function begin(flat) {
  return {
    shape: shapeOf(flat.corners), half: flat.half, perUnit: flat.perUnit,
    sizes: flat.sizes.map((s, i) => ({ ...s, id: `s${i + 1}`, text: null, value: null, person: false, seen: false, first: null })),
    loose: flat.loose.map((t, i) => ({ ...t, id: `t${i + 1}`, seen: false })),
    sames: [], unit: "mm", unitSaid: false, thickness: null, odd: false,
  };
}

const kindOf = (tie) => (tie.angle ? "angle" : "length");
const markOf = (state, tie) => ({ kind: kindOf(tie), long: pixelsOf(state.shape, tie) });
export const measured = (state, tie) => pixelsOf(state.shape, tie) / (tie.angle ? 1 : state.perUnit);

// How far rounded numbers may be apart: half of the last decimal that the drawing uses.
function slackOf(sizes) {
  const most = (angle) => Math.max(0, ...sizes.filter((s) => s.text && Boolean(s.tie?.angle) === angle).map((s) => decimals(s.text)));
  return { length: 0.5 * 10 ** -Math.max(most(false), 1), angle: 0.5 * 10 ** -most(true) };
}

// What the letters say by themselves: {value, text} when one reading fits its line and no other one that was seen does.
function plainly({ readings, kind }, state, tie) {
  const mark = { kind, long: pixelsOf(state.shape, tie) };
  const fit = readings.filter((r) => fitsLine(r.value, mark, state.perUnit) && !r.like);
  const values = new Set(fit.map((r) => r.value));
  return values.size === 1 && fit.some((r) => r.seen) ? fit.find((r) => r.seen) : null;
}

// How far a value is from its line in the picture: in pixels, an angle as at the end of a line of 100.
const misfit = (state, { kind, value, measured: is }) => Math.abs(value - is) * (kind === "angle" ? 1.75 : state.perUnit);
const round = (n, slack) => Number(n.toFixed(Math.max(2, Math.round(-Math.log10(2 * slack)))));

// Goes through all of it again: {list, question, corners, done, missing, wrong}. `list`: {id, how: "read" | "worked" |
// "unsure" | "missing" | "person", kind, value, text, reason, uses, measured, tie, size} for each size and each bare edge.
export function settle(state) {
  const { shape } = state;
  const slack = slackOf([...state.sizes.map((s) => (s.person ? s : { ...s, text: s.readings.find((r) => r.seen && r.fits)?.text })), ...state.sizes.filter((s) => s.person)]);
  const list = state.sizes.map((size) => {
    const { id, kind, tie } = size;
    const row = { id, kind, tie, size, value: null, text: null, reason: null, uses: [], measured: tie && measured(state, tie) };
    if (!tie) return { ...row, how: "unsure", ask: "place" };
    if (size.person) return { ...row, how: "person", value: size.value, text: size.text };
    const read = plainly(size, state, tie);
    return read ? { ...row, how: "read", value: read.value, text: read.text } : { ...row, how: "open" };
  });
  const known = () => list.filter((r) => r.tie && r.value !== null && r.how !== "worked").map(({ id, value, text, tie }) => ({ id, value, text, tie }));
  const net = (without) => netOf(shape, [...known().filter((s) => s !== without && s.id !== without), ...state.sames.filter((s) => s.same).map((s) => ({ id: s.id, tie: { same: s } }))], slack);
  const apart = (a, sum, tie) => Math.abs(a - sum.value) > sum.slack + (tie.angle ? slack.angle : slack.length) + 1e-6;

  // First those that others give, then those that only the line speaks for.
  const sure = net();
  for (const row of list.filter((r) => r.how === "open")) {
    const { readings } = row.size;
    const sum = sure.valueOf(row.tie);
    const seen = readings.filter((r) => !r.like);
    if (sum) {
      Object.assign(row, { reason: textOf(sum), uses: [...sum.uses] });
      const right = [...new Set(readings.filter((r) => !apart(r.value, sum, row.tie)).map((r) => r.value))];
      if (right.length === 1) {
        const { value, text } = readings.find((r) => r.value === right[0]);
        // When the letters say another number, both are shown.
        const [first] = seen.filter((r) => r.seen);
        Object.assign(row, { how: "unsure", ask: first && first.value !== value ? "clash" : "look", value, text });
      } else {
        const value = round(sum.value, slack.length);
        const fits = fitsLine(sum.value, markOf(state, row.tie), state.perUnit);
        Object.assign(row, { how: seen.some((r) => r.seen) || !fits ? "unsure" : "worked", ask: "clash", value, text: `${show(value, 4)}${row.kind === "angle" ? "°" : ""}` });
        if (row.how === "worked") row.ask = null;
      }
    }
  }
  for (const row of list.filter((r) => r.how === "open")) {
    const fit = row.size.readings.filter((r) => !r.like && fitsLine(r.value, markOf(state, row.tie), state.perUnit));
    const one = new Set(fit.map((r) => r.value)).size === 1 ? fit[0] : null;
    Object.assign(row, one ? { how: "unsure", ask: "line", value: one.value, text: one.text } : { how: row.size.readings.length ? "unsure" : "missing", ask: "type" });
  }

  // Each size against all others.
  const clashes = [];
  for (const row of list) {
    if (!row.tie || row.value === null || row.how === "worked" || row.ask === "clash") continue;
    const sum = net(row.id).valueOf(row.tie);
    if (!sum || !apart(row.value, sum, row.tie)) continue;
    clashes.push({ row, sum });
  }

  // The edges that have no size of their own.
  const all = net();
  shape.sides.forEach((side, i) => {
    const tie = tieOfSide(shape, i);
    if (list.some((r) => r.tie && sameTie(r.tie, tie))) return;
    const sum = all.valueOf(tie);
    const row = { id: `e${i + 1}`, side: i, kind: "length", tie, size: null, measured: measured(state, tie), uses: sum ? [...sum.uses] : [], reason: sum && textOf(sum), value: sum && round(sum.value, slack.length) };
    list.push({ ...row, how: sum ? "worked" : "missing", text: sum ? show(row.value, 4) : null });
  });

  const done = all.done();
  const corners = done ? all.corners() : null;
  const wrong = corners && misshapen(state, corners);
  const missing = done ? 0 : stillMissing(state, list, net, known, slack);
  return { list, slack, done, missing, wrong, corners, question: questionOf(state, { list, clashes, all, done, wrong }) };
}

// Two neighbours of an outline may meet, no other edges may touch.
function crossed(corners) {
  const n = corners.length;
  const side = (p, q, r) => Math.sign((q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]));
  for (let i = 0; i < n; i += 1) for (let k = i + 2; k < n; k += 1) {
    if (i === 0 && k === n - 1) continue;
    const [a, b, c, d] = [corners[i], corners[(i + 1) % n], corners[k], corners[(k + 1) % n]];
    if (side(a, b, c) !== side(a, b, d) && side(c, d, a) !== side(c, d, b)) return true;
  }
  return false;
}

// "crossed": these numbers make no part. "unlike": a part, but not the one in the picture. Else null.
function misshapen(state, corners) {
  const at = corners.map((c) => c.map((s) => s.value));
  if (crossed(at)) return "crossed";
  const off = [0, 1].map((k) => at.map((p, i) => p[k] * state.perUnit - state.shape.corners[i][k]));
  const middle = off.map((list) => (Math.max(...list) + Math.min(...list)) / 2);
  const large = Math.max(...[0, 1].map((k) => Math.max(...state.shape.corners.map((p) => p[k])) - Math.min(...state.shape.corners.map((p) => p[k]))));
  const worst = Math.max(...off.flatMap((list, k) => list.map((v) => Math.abs(v - middle[k]))));
  return worst > Math.max(3, 0.008 * large) ? "unlike" : null;
}

// Two levels that are drawn in one line, but that no size ties together.
function inLine({ shape, sames }, all) {
  for (const axis of ["x", "y"]) {
    const at = shape.at[axis];
    for (let a = 0; a < at.length; a += 1) for (let b = a + 1; b < at.length; b += 1) {
      if (Math.abs(at[a] - at[b]) < IN_LINE && !all.way(axis, a, b) && !sames.some((s) => s.axis === axis && s.a === a && s.b === b)) return { axis, a, b };
    }
  }
  return null;
}

// Does one more size here lead on?
function leadsOn(state, net, known, slack, tie) {
  const count = (n) => ["x", "y"].reduce((s, axis) => s + n.parts(axis).length, 0);
  const more = netOf(state.shape, [...known, ...state.sames.filter((s) => s.same).map((s) => ({ id: s.id, tie: { same: s } })), { id: "try", value: measured(state, tie), text: "?", tie }], slack);
  return count(more) < count(net) ? more : null;
}

// How many sizes the person will be asked for before all corners are known.
function stillMissing(state, list, net, known, slack) {
  const mine = [...known()];
  let now = net();
  let n = 0;
  for (const row of list.filter((r) => r.tie && r.value === null)) {
    const more = now.done() ? null : leadsOn(state, now, mine, slack, row.tie);
    if (!more) continue;
    mine.push({ id: `try ${n}`, value: row.measured, text: "?", tie: row.tie });
    now = more;
    n += 1;
  }
  return n;
}

// The one thing to ask now, or null. What is not sure comes first, then what does not add up, then what is missing.
function questionOf(state, { list, clashes, all, done, wrong }) {
  const lost = list.find((r) => r.ask === "place" && !r.size.seen);
  if (lost) return { type: "place", row: lost };
  const open = list.find((r) => r.how === "unsure" && r.ask !== "place" && !(r.size.seen && r.value !== null));
  if (open) return { type: open.ask, row: open };
  // Sizes that do not add up: of all that are in it, the one that the person has not said yet and that fits its line worst.
  const inIt = list.filter((r) => r.size && !r.size.seen && r.value !== null && clashes.some(({ row, sum }) => row === r || sum.uses.has(r.id)));
  const [part] = inIt.sort((a, b) => misfit(state, b) - misfit(state, a));
  if (part) {
    const mine = clashes.find(({ row }) => row === part);
    const { row, sum } = mine ?? clashes.find((c) => c.sum.uses.has(part.id));
    return { type: "sum", row: part, value: mine ? round(sum.value, 0.005) : null, reason: mine ? textOf(sum) : `${row.text} is not ${textOf(sum)}`, uses: [row.id, ...sum.uses].filter((id) => id !== part.id) };
  }
  if (clashes.length) return { type: "never", rows: clashes.map(({ row }) => row) };
  const same = done ? null : inLine(state, all);
  if (same) return { type: "same", ...same };
  if (!done) {
    // A dimension line without a number that can be read, then the longest edge.
    const left = list.filter((r) => r.tie && r.value === null).sort((a, b) => Boolean(b.size) - Boolean(a.size) || b.measured - a.measured);
    const known = list.filter((r) => r.tie && r.value !== null && r.how !== "worked");
    const slack = slackOf(known);
    const next = left.find((r) => leadsOn(state, all, known, slack, r.tie)) ?? left[0];
    return next ? { type: "missing", row: next } : { type: "never", rows: [] };
  }
  if (wrong === "crossed") return { type: "crossed" };
  if (wrong && !state.odd) return { type: "unlike" };
  // A text with a digit, or an arrow, that belongs to nothing: perhaps a size that was not understood.
  const loose = state.loose.find((t) => !t.seen && (t.arrow || t.number || t.texts.some((s) => /\d/.test(s))));
  return loose ? { type: "loose", loose } : null;
}

// What the person says. Each gives a new state.
const change = (state, id, by) => ({ ...state, odd: false, sizes: state.sizes.map((s) => (s.id === id ? { ...s, ...by } : s)) });

// The value of a size or of a bare edge: `value` a number, `text` as it was typed. `row` from the list.
export function answer(state, row, value, text) {
  if (row.size) {
    const first = row.size.first ?? (row.how === "person" ? null : { text: row.size.said, value: row.how === "read" ? row.value : null });
    return change(state, row.id, { person: true, seen: true, value, text, first });
  }
  const size = { id: `p${row.side + 1}`, kind: "length", tie: row.tie, mark: null, readings: [], said: null, box: null, at: null, crop: null, person: true, seen: true, value, text, first: null };
  return { ...state, odd: false, sizes: [...state.sizes, size] };
}
// "Yes, that is right."
export const agree = (state, row) => (["unsure", "worked"].includes(row.how) && row.value !== null ? answer(state, row, row.value, row.text) : change(state, row.id, { seen: true }));
// This line or text measures nothing of the part.
export const leaveOut = (state, { row, loose }) => (row ? { ...state, sizes: state.sizes.filter((s) => s.id !== row.id) } : { ...state, loose: state.loose.map((t) => (t.id === loose.id ? { ...t, seen: true } : t)) });
export const inOneLine = (state, { axis, a, b }, same) => ({ ...state, sames: [...state.sames, { id: `l${state.sames.length + 1}`, axis, a, b, same }] });
export const oddly = (state) => ({ ...state, odd: true });
// Takes back what the person said about a size.
export const forget = (state, id) => (id.startsWith("p") ? { ...state, sizes: state.sizes.filter((s) => s.id !== id) } : change(state, id, { person: false, seen: false, value: null, text: null, first: null }));
