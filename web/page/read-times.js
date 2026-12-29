// Is 2x 60 two times 60, or 2 by 60 (#63)? The sheet itself has to show it: the length fits its dimension line with two arrows,
// the number before it does not, and no shape on the sheet is as long as the one and as wide as the other, closed or open. Where a picture
// can hold one (#88), nobody knows. Original code.

import { toSegment } from "./geometry.js";
import { boxOf } from "./read-near.js";

const SLIP = 0.6; // points, as for a length (read.js)
const DASH = 12; // points: no hidden line has a longer gap, also when one of its strokes is not seen
const STROKE = 20; // points: no stroke of a hidden line is longer
const FEW = 4; // sizes that show how a sheet writes its numbers
const MOST = 1.5e6; // lines and arcs looked at for all counts of a page: beyond that nothing is shown to be a count, and the page asks

// Does the sheet write its whole sizes with a point, 2.00, and none without? Then a 2 is no size. 12.5 does not show that.
// Neither do 1.125 and 0.875 alone; but when all sizes have the same number of digits behind the point and one of them ends
// in a 0, as 3.450, then the sheet writes its zeros, and a 2 would be 2.000 (#95). `sizes`: the main readings. Returns "whole",
// "zeros" or "".
export function pointed(sizes) {
  const texts = sizes.filter((m) => ["length", "diameter", "radius"].includes(m.kind)).map((m) => m.text);
  if (texts.some((t) => /[.,]0+(?!\d)/.test(t)) && !texts.some((t) => /^[ØR]?\d+(?!\d|[.,/]| \d)/.test(t))) return "whole";
  const digits = texts.map((t) => t?.match(/^[ØR]?\d*[.,](\d+)(?: ?(?:mm|in|"))?$/)?.[1]);
  return digits.length >= FEW && digits.every((d) => d?.length === digits[0]?.length) && digits.some((d) => d?.endsWith("0")) ? "zeros" : "";
}

// `either`: {n, apart: is it written as two sides, with blanks or without any}, from read-words.js. `fits`: does this value fit the line?
export function isCount({ main, place, fits, perPoint, near, points, far, pairs }) {
  const { n, apart } = main.either;
  if (!place?.pair || place.circle || !perPoint || !fits(main.value) || fits(n)) return false;
  const written = /\d[.,]\d|^[.,]\d/.test(main.text) && points;
  if (written === "whole") return true;
  if ((apart && !written) || near.looked > MOST) return false;
  const strip = between(near, place.pair, far);
  near.looked = (near.looked ?? 0) + strip.all.length;
  // Zeros show less than a whole size with its point: a drawn slot of just these two sides is still asked about.
  return !hides(near, strip, n / perPoint) && !shaped(strip, n / perPoint) && (Boolean(written) || !stepped(near, strip, n / perPoint, pairs));
}

// Places along this dimension and across it, and all that is drawn between its two ends, however far from the dimension line:
// `far` is the longer side of the page.
function between(near, { p, q, long }, far) {
  const way = [(q[0] - p[0]) / long, (q[1] - p[1]) / long];
  const local = ([x, y]) => [(x - p[0]) * way[0] + (y - p[1]) * way[1], (y - p[1]) * way[0] - (x - p[0]) * way[1]];
  const at = (u, v) => [p[0] + u * way[0] - v * way[1], p[1] + u * way[1] + v * way[0]];
  const box = boxOf([at(-1, -far), at(long + 1, -far), at(long + 1, far), at(-1, far)]);
  // The sides of a filled shape are lines too, but not those of an arrow: it has three corners, or four and no two sides that go the same way.
  const filled = near.fills.in(box).map((f) => f.map((p, i) => [p, f[(i + 1) % f.length]])).filter((s) => s.length > 4 || (s.length === 4 && (level(s[0], s[2]) || level(s[1], s[3])))).flat().map((line) => ({ line, full: true }));
  return { long, way, local, at, all: [...near.in(box), ...filled] };
}

// Do these two lines go the same way, or the opposite one?
function level([a, b], [c, d]) {
  const [v, w] = [[b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]];
  return Math.abs(v[0] * w[1] - v[1] * w[0]) < 0.03 * Math.hypot(...v) * Math.hypot(...w);
}

// Does something that nobody looks into reach from one end of this dimension to the other, and is it as wide as the count says?
function hides(near, { long, local }, wide) {
  return near.opaque.some(([x0, y0, x1, y1]) => {
    const [from, low, to, high] = boxOf([[x0, y0], [x1, y0], [x1, y1], [x0, y1]].map(local));
    return from < 2 * SLIP && to > long - 2 * SLIP && high - low > wide - 2 * SLIP;
  });
}

// Is there a notch, a step or a flange of these two sides: one long side, and at an end of it a short one, each with its
// corners round, cut or sharp? A long side that runs on past the dimension counts when both ends have their short side, or
// when another one is `wide` away and lines close both ends. `pairs`: the dimension lines of the sheet. They and the lines
// that lead to them are no sides. Such a line is known by its end, which touches nothing: a side goes on at both ends.
function stepped(near, { long, way, local, at, all }, wide, pairs) {
  // The dimension lines along this one, by their place across, and the places of arrows at its two ends: a page can have many.
  const [dims, tips] = [new Map(), [[], []]];
  for (const { p, q } of pairs) {
    const [a, b] = [local(p), local(q)];
    for (const [u, v] of [a, b]) for (const i of [0, 1]) if (Math.abs(u - i * long) < 2 * SLIP) tips[i].push(v);
    if (Math.abs(a[1] - b[1]) > 0.3) continue;
    const key = Math.round(a[1]);
    if (!dims.has(key)) dims.set(key, []);
    dims.get(key).push({ v: a[1], from: Math.min(a[0], b[0]) - 1, to: Math.max(a[0], b[0]) + 1 });
  }
  const isDimension = (v, from, to) => [-1, 0, 1].some((k) => dims.get(Math.round(v) + k)?.some((d) => Math.abs(d.v - v) < 0.3 && from > d.from && to < d.to));
  const touched = (own, [u, v]) => {
    const [x, y] = at(u, v);
    return near.in([x - 2 * SLIP, y - 2 * SLIP, x + 2 * SLIP, y + 2 * SLIP]).some(({ line, arc }) => {
      if (arc) return arc.ends.some((e) => Math.hypot(e[0] - x, e[1] - y) < 2 * SLIP);
      if (line === own || toSegment([x, y], line[0], line[1]) > 2 * SLIP) return false;
      const [a, b] = [local(line[0]), local(line[1])];
      return Math.abs(a[0] - b[0]) > 0.3 && !(Math.abs(a[1] - b[1]) < 0.3 && isDimension(a[1], Math.min(a[0], b[0]), Math.max(a[0], b[0])));
    });
  };
  // One of the single strokes of a hidden line: another one as long goes on behind it, after a gap that is shorter.
  const isStroke = (own, [a, b]) => {
    const [low, high] = [Math.min(a[1], b[1]), Math.max(a[1], b[1])];
    const gap = Math.min(DASH, high - low);
    return high - low < STROKE && near.in(boxOf([at(a[0], low - gap), at(a[0], high + gap)])).some(({ line }) => {
      if (!line || line === own) return false;
      const [c, d] = [local(line[0]), local(line[1])];
      const [from, to] = [Math.min(c[1], d[1]), Math.max(c[1], d[1])];
      return [c, d].every((p) => Math.abs(p[0] - a[0]) < 0.3) && Math.abs(to - from - high + low) < 0.3 && Math.max(from - high, low - to) > 0.3;
    });
  };
  const leads = (line, [a, b], i) => tips[i].some((v) => v > Math.min(a[1], b[1]) - SLIP && v < Math.max(a[1], b[1]) + SLIP) && !(touched(line, a) && touched(line, b)) && !isStroke(line, [a, b]);
  // sides: by their place across. ends: what is drawn at each end, from `low` to `high`.
  const [sides, ends] = [new Map(), [[], []]];
  for (const { line, arc, full } of all) {
    const points = line ? [local(line[0]), local(line[1])] : onArc(arc, way).map(local);
    const [from, low, to, high] = boxOf(points);
    if (line && high - low < 0.3) {
      if (Math.min(to, long) - Math.max(from, 0) < SLIP || isDimension(low, from, to)) continue;
      const key = Math.round(low / SLIP);
      const old = [key - 1, key, key + 1].map((k) => sides.get(k)).find(Boolean);
      const side = old ?? { v: low, from: Infinity, to: -Infinity };
      Object.assign(side, { from: Math.min(side.from, from), to: Math.max(side.to, to) });
      if (!old) sides.set(key, side);
      continue;
    }
    for (const [i, u] of [0, long].entries()) {
      if (!points.some((p) => Math.abs(p[0] - u) < SLIP) || high - low < 0.3) continue;
      const upright = Boolean(line) && to - from < 0.3;
      if (!(upright && !full && leads(line, points, i))) ends[i].push({ low, high, upright });
    }
  }
  const corner = Math.min(long, wide) / 2 + 2 * SLIP;
  for (const list of ends) list.sort((a, b) => a.low - b.low);
  // Does an outline turn here with a sharp corner, at the end `i`? Then it does not go on to a side farther away.
  const turns = (v, i) => [-1, 0, 1].some((k) => {
    const side = sides.get(Math.round(v / SLIP) + k);
    return side && Math.abs(side.v - v) < SLIP && side.from < i * long + SLIP && side.to > i * long - SLIP;
  });
  // Does what is drawn at this end go from one side to the other? `cut`: also what goes on beyond them. The marks in the middle of
  // two holes above each other do not: there is nothing between them.
  const closes = (list, low, high, cut) => {
    const here = cut ? list.filter((s) => s.high > low && s.low < high) : inside(list, low - 2 * SLIP, high + 2 * SLIP);
    if (!here.some((s) => s.low <= low + corner) || !here.some((s) => s.high >= high - corner)) return false;
    let to = here[0].high;
    for (const s of here) {
      if (s.low > to + DASH) return false;
      to = Math.max(to, s.high);
    }
    const i = ends.indexOf(list);
    if ((to < high - 2 * SLIP && turns(to, i)) || (here[0].low > low + 2 * SLIP && turns(here[0].low, i))) return false;
    // Only the round corner of a side that goes on beyond this place: that one is longer.
    const past = (s) => s.upright && here.some((h) => Math.min(Math.abs(s.low - h.high), Math.abs(s.high - h.low)) < 2 * SLIP);
    return cut || here.some((s) => s.upright) || !list.some((s) => !here.includes(s) && past(s));
  };
  // An inner corner of an open notch can be as large as the notch is deep.
  const most = Math.min(wide, long / 2) + 2 * SLIP;
  const longer = [...sides.values()].filter((s) => s.from <= most && s.to >= long - most).sort((a, b) => a.v - b.v);
  return longer.some((s) => [s.v, s.v - wide].some((low) => {
    const closed = ends.map((list) => closes(list, low, low + wide, false));
    return s.from > -2 * SLIP && s.to < long + 2 * SLIP ? closed.some(Boolean) : closed.every(Boolean);
  })) || apart(longer, wide).some(([a, b]) => a !== b && ends.every((list) => closes(list, a.v, b.v, true)));
}

// Those of a list in the order of `low` that lie between these two places.
function inside(list, low, high) {
  let [a, b] = [0, list.length];
  while (a < b) {
    const mid = (a + b) >> 1;
    if (list[mid].low > low) b = mid;
    else a = mid + 1;
  }
  const out = [];
  for (; a < list.length && list[a].low < high; a += 1) if (list[a].high < high) out.push(list[a]);
  return out;
}

// The two ends of an arc and its outermost places along the dimension. A whole circle is no side.
function onArc({ centre, radius, from, sweep, ends }, way) {
  if (sweep > 6) return ends;
  const t = Math.atan2(way[1], way[0]);
  const on = [t, t + Math.PI].filter((a) => (((a - from) % (2 * Math.PI)) + 2 * Math.PI) % (2 * Math.PI) <= sweep);
  return [...ends, ...on.map((a) => [centre[0] + radius * Math.cos(a), centre[1] + radius * Math.sin(a)])];
}

// Is there a slot, a pocket or a rectangle between the two ends of this dimension, `wide` points across? Its corners can be
// round or cut, by up to half of its shorter side, so its longer sides are drawn at least between these corners. A side can be
// drawn in pieces.
function shaped({ long, local, all }, wide) {
  const [flat, upright] = [new Map(), []];
  for (const { line } of all) {
    if (!line) continue;
    const [a, b] = [local(line[0]), local(line[1])];
    if (Math.min(a[0], b[0]) < -SLIP || Math.max(a[0], b[0]) > long + SLIP) continue;
    if (Math.abs(a[1] - b[1]) < 0.3 && Math.abs(a[0] - b[0]) > SLIP) {
      const key = Math.round(a[1] / SLIP);
      const old = [key - 1, key, key + 1].map((k) => flat.get(k)).find(Boolean);
      const side = old ?? { v: a[1], from: Infinity, to: -Infinity };
      Object.assign(side, { from: Math.min(side.from, a[0], b[0]), to: Math.max(side.to, a[0], b[0]) });
      if (!old) flat.set(key, side);
    } else if (Math.abs(a[0] - b[0]) < 0.3 && [0, long].some((u) => Math.abs(a[0] - u) < SLIP)) upright.push({ end: a[0] > long / 2, from: Math.min(a[1], b[1]), to: Math.max(a[1], b[1]) });
  }
  const like = (a, b) => Math.abs(a - b) < 2 * SLIP;
  const whole = (side, size, other) => like(side.to - side.from, size) || (size > other && like(side.to - side.from, size - other));
  const corner = Math.min(long, wide) / 2 + 2 * SLIP;
  const middle = long > wide ? [corner, long - corner] : [long / 2, long / 2];
  const sides = [...flat.values()].filter((s) => s.from <= middle[0] && s.to >= middle[1]).sort((a, b) => a.v - b.v);
  // When the sides along the length are the shorter ones, both of the others have to be there too.
  const closed = (low, high) => [false, true].every((end) => {
    const here = upright.filter((s) => s.end === end && s.to > low && s.from < high);
    return here.some((s) => s.from <= low + corner) && here.some((s) => s.to >= high - corner);
  });
  const ends = upright.filter((s) => whole(s, wide, long));
  return apart(sides, wide).some(([a, b]) => long > wide || closed(a.v, b.v)) || ends.some((a) => !a.end && ends.some((b) => b.end && like(a.from, b.from) && like(a.to, b.to)));
}

// The pairs of these, given from the lowest on, that are so far from each other. Two sides closer than a line is thick can be
// one here: that one counts as both.
function apart(sides, wide) {
  const pairs = [];
  let i = 0;
  for (const [last, s] of sides.entries()) {
    while (s.v - sides[i].v > wide + 2 * SLIP) i += 1;
    for (let k = i; k <= last && Math.abs(s.v - sides[k].v - wide) < 2 * SLIP; k += 1) pairs.push([sides[k], s]);
  }
  return pairs;
}
