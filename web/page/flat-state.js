// What is known about a flat outline and its holes (#31): each size is read, worked out from others with the reason, not sure,
// or missing. Nothing is taken from the pixels without a word: a length that is measured in the picture is only offered. The
// person can change every value, and what the person says wins. What is asked next: flat-next.js. Original code.

import { coverOf, haveRoom } from "./flat-holes.js";
import { fitsLine, measureOf, netOf, pixelsOf, sameTie, shapeOf, tieOfSide } from "./flat-solve.js";
import { show, textOf } from "./flat-sum.js";

const IN_LINE = 1.2; // pixels: two places that are drawn at one height
const decimals = (text) => text?.match(/\.(\d+)/)?.[1].length ?? 0;
export const isRound = ({ kind }) => ["diameter", "radius"].includes(kind);

// {shape, perUnit, sizes, loose, lines, sames, through, unit}: what the reader found (flat.js), and what the person adds.
// A size: {id, kind, tie, mark, readings, text, value, person, seen, ...}; `seen`: the person has looked at it and agrees;
// `first`: what was read, when the person said something else.
export function begin(flat, unit = flat.unit) {
  return {
    shape: shapeOf(flat.corners, flat.holes), half: flat.half, perUnit: flat.perUnit, reader: flat.reader,
    sizes: flat.sizes.map((s, i) => ({ ...s, id: `s${i + 1}`, text: null, value: null, person: false, seen: false, changed: false, first: null, was: { count: s.count, typical: s.typical, words: s.words, tolerance: s.tolerance } })),
    loose: flat.loose.map((t, i) => ({ ...t, id: `t${i + 1}` })), looseSeen: false, lines: flat.lines, linesSeen: false,
    out: [], sames: [], through: false, unit, odd: false,
  };
}

const kindOf = (tie) => (tie.angle ? "angle" : tie.round !== undefined ? "diameter" : "length");
const markOf = (state, tie, kind = kindOf(tie)) => ({ kind, long: pixelsOf(state.shape, tie) });
export const measured = (state, tie, kind = kindOf(tie)) => measureOf(kind, pixelsOf(state.shape, tie)) / (tie.angle ? 1 : state.perUnit);

// How far rounded numbers may be apart: half of the last decimal that the drawing uses.
export function slackOf(sizes) {
  const most = (angle) => Math.max(0, ...sizes.filter((s) => s.text && Boolean(s.tie?.angle) === angle).map((s) => decimals(s.text)));
  return { length: 0.5 * 10 ** -Math.max(most(false), 1), angle: 0.5 * 10 ** -most(true) };
}

// What the letters say by themselves: one reading that fits its line, and no other one that does.
function plainly({ readings, kind }, state, tie) {
  const fit = readings.filter((r) => fitsLine(r.value, markOf(state, tie, kind), state.perUnit));
  return fit.length === 1 && fit[0].seen ? fit[0] : null;
}

export const round = (n, slack) => Number(n.toFixed(Math.max(2, Math.round(-Math.log10(2 * slack)))));
const withSign = (kind, text) => (kind === "angle" ? `${text}°` : kind === "diameter" ? `Ø${text}` : text);

// Places that are drawn in one line, but that no size ties together: [{axis, a, b}] of the holes, or of a corner and another place.
export function inLine({ shape, sames }, all, holes) {
  const out = [];
  for (const axis of ["x", "y"]) {
    const at = shape.at[axis];
    const isHole = (l) => shape.levels[axis].slice(shape.n).includes(l);
    for (let a = 0; a < at.length; a += 1) for (let b = a + 1; b < at.length; b += 1) {
      if (Math.abs(at[a] - at[b]) < IN_LINE && (isHole(a) && isHole(b)) === holes && !all.way(axis, a, b) && !sames.some((s) => s.axis === axis && s.a === a && s.b === b)) out.push({ axis, a, b });
    }
  }
  return out;
}

// Goes through all of it again: {list, clashes, all, slack, cover, corners, done, missing, wrong}. `list`: {id, how: "read" |
// "right" | "worked" | "unsure" | "missing" | "person", kind, value, text, reason, uses, measured, tie, size} for each size, and for
// each bare edge and hole. A row that is "read" waits for the person's look; "right" and "person" have had it.
export function settle(state) {
  const { shape } = state;
  const slack = slackOf(state.sizes.map((s) => (s.person ? s : { ...s, text: s.readings.find((r) => r.seen)?.text })));
  const list = state.sizes.map((size) => {
    const { id, kind, tie } = size;
    const row = { id, kind, tie, size, value: null, text: null, reason: null, uses: [], measured: tie && measured(state, tie, kind) };
    if (!tie) return { ...row, how: "unsure", ask: "place" };
    if (size.person) return { ...row, how: size.changed ? "person" : "right", value: size.value, text: size.text };
    const read = plainly(size, state, tie);
    return read ? { ...row, how: "read", value: read.value, text: read.text } : { ...row, how: "open" };
  });
  // Those for reference last: a corner goes by one only when nothing else gives it.
  const known = () => list.filter((r) => r.tie && r.value !== null && r.how !== "worked").sort((a, b) => (a.size?.role === "reference") - (b.size?.role === "reference")).map(({ id, value, text, tie }) => ({ id, value, text, tie }));
  const sames = state.sames.filter((s) => s.same).map((s) => ({ id: s.id, tie: { same: s } }));
  const net = (without) => netOf(shape, [...known().filter((s) => s.id !== without), ...sames], slack);
  const apart = (a, sum, tie) => Math.abs(a - sum.value) > sum.slack + (tie.angle ? slack.angle : slack.length) + 1e-6;

  // First those that others give, then those that only the line speaks for.
  const sure = net();
  for (const row of list.filter((r) => r.how === "open")) {
    const { readings } = row.size;
    const sum = sure.valueOf(row.tie);
    if (!sum) continue;
    Object.assign(row, { reason: textOf(sum), uses: [...sum.uses] });
    const right = readings.filter((r) => !apart(r.value, sum, row.tie));
    const [first] = readings.filter((r) => r.seen);
    // When the letters say another number, both are shown.
    if (right.length === 1) Object.assign(row, { how: "unsure", ask: first && first.value !== right[0].value ? "clash" : "look", value: right[0].value, text: right[0].text });
    else {
      const value = round(sum.value, slack.length);
      const worked = !first && fitsLine(sum.value, markOf(state, row.tie), state.perUnit);
      Object.assign(row, { how: worked ? "worked" : "unsure", ask: worked ? null : "clash", value, text: withSign(row.kind, show(value, 4)) });
    }
  }
  for (const row of list.filter((r) => r.how === "open")) {
    const { readings } = row.size;
    const fit = readings.filter((r) => fitsLine(r.value, markOf(state, row.tie, row.kind), state.perUnit));
    const one = fit.length === 1 ? fit[0] : null;
    Object.assign(row, one ? { how: "unsure", ask: "line", value: one.value, text: one.text } : { how: readings.length ? "unsure" : "missing", ask: "type" });
  }

  // Each size against all others.
  const clashes = [];
  for (const row of list) {
    if (!row.tie || row.value === null || row.how === "worked" || row.ask === "clash") continue;
    const sum = net(row.id).valueOf(row.tie);
    if (sum && apart(row.value, sum, row.tie)) clashes.push({ row, sum });
  }

  // The edges that have no size of their own, the holes without one, and where a hole is that nothing says.
  const all = net();
  const bare = (id, tie, kind = "length") => {
    const sum = all.valueOf(tie);
    const value = sum && round(sum.value, slack.length);
    list.push({ id, kind, tie, size: null, measured: measured(state, tie, kind), how: sum ? "worked" : "missing", value, text: sum && show(value, 4), reason: sum && textOf(sum), uses: sum ? [...sum.uses] : [] });
  };
  shape.sides.forEach((_, i) => {
    const tie = tieOfSide(shape, i);
    if (!list.some((r) => r.tie && sameTie(r.tie, tie))) bare(`e${i + 1}`, tie);
  });
  const cover = coverOf(shape.holes, list.filter((r) => r.size && r.tie?.round !== undefined));
  for (const i of cover.free) bare(`h${i + 1}`, { round: i }, "diameter");
  for (const axis of ["x", "y"]) {
    const at = shape.at[axis];
    const isCorner = (l) => shape.levels[axis].slice(0, shape.n).includes(l);
    // From the left edge, and from the lowest one.
    const from = [...at.keys()].filter(isCorner).reduce((a, b) => ((axis === "x" ? at[b] < at[a] : at[b] > at[a]) ? b : a));
    // Holes that are drawn in line are asked about first, and then one size says it for all of them.
    const asked = inLine(state, all, true).filter((p) => p.axis === axis).map(({ b }) => b);
    for (const part of all.parts(axis)) {
      if (part.some((l) => isCorner(l) || asked.includes(l))) continue;
      const tie = axis === "x" ? { axis, from, to: part[0] } : { axis, from: part[0], to: from };
      if (!list.some((r) => r.tie && sameTie(r.tie, tie))) bare(`p${axis}${part[0]}`, tie);
    }
  }

  const done = all.done() && list.every((r) => r.tie?.round === undefined || r.value !== null);
  const corners = done ? all.corners() : null;
  const missing = done ? 0 : stillMissing(state, list, net(), known(), slack);
  return { list, clashes, all, slack, cover, done, missing, corners, wrong: corners && misshapen(state, corners, list, cover) };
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

// Half of what a size says across its hole, or what it says when it is a radius.
export const radiusOf = ({ kind, value }) => (kind === "radius" ? value : value / 2);

// "crossed", "room": these numbers make no part. "unlike": a part, but not the one in the picture. Else null.
function misshapen(state, corners, list, cover) {
  const { shape } = state;
  const at = corners.map((c) => c.map((s) => s.value));
  if (crossed(at.slice(0, shape.n))) return "crossed";
  const holes = list.filter((r) => r.tie?.round !== undefined).flatMap((r) => (cover.of.get(r.id) ?? [r.tie.round]).map((i) => ({ centre: at[shape.n + i], radius: radiusOf(r) })));
  if (!haveRoom(at.slice(0, shape.n), holes)) return "room";
  const off = [0, 1].map((k) => at.map((p, i) => p[k] * state.perUnit - shape.corners[i][k]));
  const middle = off.map((all) => (Math.max(...all) + Math.min(...all)) / 2);
  const large = Math.max(...[0, 1].map((k) => Math.max(...shape.corners.map((p) => p[k])) - Math.min(...shape.corners.map((p) => p[k]))));
  const worst = Math.max(...off.flatMap((all, k) => all.map((v) => Math.abs(v - middle[k]))));
  return worst > Math.max(3, 0.008 * large) ? "unlike" : null;
}

// Does one more size here lead on? Then what is known with it.
export function leadsOn(state, net, known, slack, tie) {
  const count = (n) => ["x", "y"].reduce((s, axis) => s + n.parts(axis).length, 0);
  const more = netOf(state.shape, [...known, ...state.sames.filter((s) => s.same).map((s) => ({ id: s.id, tie: { same: s } })), { id: "try", value: measured(state, tie), text: "?", tie }], slack);
  return count(more) < count(net) ? more : null;
}

// How many sizes the person will be asked for before all places are known.
function stillMissing(state, list, net, known, slack) {
  const mine = [...known];
  let now = net;
  let n = list.filter((r) => r.tie?.round !== undefined && r.value === null).length;
  for (const row of list.filter((r) => r.tie && r.tie.round === undefined && r.value === null)) {
    const more = now.done() ? null : leadsOn(state, now, mine, slack, row.tie);
    if (!more) continue;
    mine.push({ id: `try ${n}`, value: row.measured, text: "?", tie: row.tie });
    now = more;
    n += 1;
  }
  return n;
}

// What the person says. Each gives a new state.
const change = (state, id, by) => ({ ...state, odd: false, sizes: state.sizes.map((s) => (s.id === id ? { ...s, ...by } : s)) });
const toleranceText = (t) => (t ? `${t.upper} ${t.lower}` : "");

// The value of a size, or of an edge or a hole without one: `value` a number, `text` as it was typed. `more`: {count,
// tolerance}, when they were typed too. `row` from the list.
export function answer(state, row, value, text, more = {}) {
  const { size } = row;
  if (size) {
    const [read] = size.readings.filter((r) => r.seen);
    const same = read?.value === value && read.text === text && Object.entries(more).every(([k, v]) => (k === "tolerance" ? toleranceText(v) === toleranceText(size.tolerance) : v === size[k]));
    const first = size.first ?? { text: size.said, value: read?.value ?? null };
    return change(state, row.id, { ...more, person: true, seen: true, value, text, changed: size.changed || !same, first });
  }
  const id = `n${row.id}`;
  const made = { id, kind: row.kind, tie: row.tie, mark: null, readings: [], said: null, words: null, count: 1, typical: false, tolerance: null, role: null, sure: null, hints: [], box: null, at: null, crop: null, person: true, seen: true, changed: true, value, text, first: null };
  return { ...state, odd: false, sizes: [...state.sizes, { ...made, ...more }] };
}
// "Yes, that is right."
export const agree = (state, row) => answer(state, row, row.value, row.text);
// This dimension line measures nothing of the outline. It is kept in `out`, so that the person can take that back; `as`:
// "thickness" when the person says that it is that.
const drop = (state, id) => ({ ...state, odd: false, sizes: state.sizes.filter((s) => s.id !== id) });
export const leaveOut = (state, { id }, as = null) => ({ ...drop(state, id), out: [...state.out, ...state.sizes.flatMap((size, at) => (size.id === id ? [{ size, as, at }] : []))] });
export function takeIn(state, id) {
  const back = state.out.find(({ size }) => size.id === id);
  if (!back) return state;
  const now = { ...state, odd: false, out: state.out.filter((o) => o !== back), sizes: state.sizes.toSpliced(back.at, 0, back.size) };
  return id.startsWith("n") ? now : forget(now, id); // one that was read is asked again
}
// For how many places a size is, and what stands beside it, when the person says something else than was read.
export const setCount = (state, id, count) => change(state, id, { count, typical: false, changed: true });
export const setWords = (state, id, words) => change(state, id, { words, changed: true });
// `by`: the pairs of one answer have one number, and are taken back together.
export function inOneLine(state, pairs, same) {
  const by = Math.max(0, ...state.sames.map((s) => s.by)) + 1;
  return { ...state, sames: [...state.sames, ...pairs.map(({ axis, a, b }, i) => ({ id: `l${by}-${i + 1}`, axis, a, b, same, by }))] };
}
export const notInOneLine = (state, by) => ({ ...state, odd: false, sames: state.sames.filter((s) => s.by !== by) });
// Takes back what the person said about a size. `more`: what stays of it, for a number that is asked again.
export function forget(state, id, more = {}) {
  if (id.startsWith("n")) return drop(state, id);
  return change(state, id, { ...state.sizes.find((s) => s.id === id).was, person: false, seen: false, changed: false, value: null, text: null, first: null, ...more });
}
