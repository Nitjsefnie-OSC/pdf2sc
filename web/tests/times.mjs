// A count before a length (#63): 2x 60 is read as two times 60, but 10 x 60 can also be a slot of 10 by 60. The page asks
// only when the sheet does not show which: the length has to fit its dimension line, the count must not, and nothing on the
// sheet may be as long as the one and as wide as the other. The pages are made up (sheet.mjs). Original code, no packages.
// Usage: node web/tests/times.mjs <built page>

import assert from "node:assert/strict";
import { H, K, L, dimension, put, read, sheet } from "./sheet.mjs";

const of = (got, value = 60) => got.result.sizes.find((s) => s.value === value && s.count > 1);
const by = (s) => s.hints.some((h) => h.includes("but it can also be"));
const sure = (content, count, what) => {
  const got = read(content);
  const s = of(got);
  assert.deepEqual([s?.count, s?.look, s?.fits, s?.others, by(s)], [count, false, true, [], false], `${what}: ${JSON.stringify(s)}`);
  assert.ok(got.offered.some((d) => d.value === 60), `${what}: offered`);
};
const asks = (content, count, what, value = 60) => {
  const got = read(content);
  const s = of(got, value);
  assert.deepEqual([s?.count, s?.look, s?.others.includes(String(count)), by(s)], [count, true, true, true], `${what}: ${JSON.stringify(s)}`);
  assert.ok(!got.offered.some((d) => d.value === value && d.count === count), `${what}: not offered`);
};
const shape = (c, points, move = [0, 0]) => {
  const p = points.map(([x, y]) => [x * K + move[0], move[1] - y * K]);
  for (const [i, a] of p.entries()) if (i % 2 === 0) c.lines.push([a, p[i + 1], false]);
  return c;
};

for (const t of ["2x 60", "2X 60", "4X 60", "10x 60"]) sure(sheet(t, [], L), Number.parseInt(t, 10), t);
sure(sheet("2X 60 ±0.1", [], L), 2, "with a tolerance");

// With blanks around the sign, or with none, it is written as the two sides of a slot: a slot can also be seen from its side only.
for (const t of ["10 x 60", "2 X 60", "10x60"]) asks(sheet(t, [], L), Number.parseInt(t, 10), t);
// On a sheet that writes no length as a whole number, a whole number is no length. One such length, and it can be one.
const point = (t, others = []) => {
  const c = sheet(t, [], L);
  c.texts = c.texts.map((o) => ({ ...o, text: { 120: "120.0", 70: "70.0" }[o.text] ?? o.text }));
  return others.reduce((all, [words, y]) => {
    dimension(all, [500, y], [500 + 30 * K, y]);
    all.texts.push(put(words, 535, y - 3));
    return all;
  }, c);
};
sure(point("10 x 60.0"), 10, "a sheet with a point in each length");
asks(point("10 x 60.0", [["30", 100]]), 10, "a sheet with one whole length");

asks(point("10 x 60.0", [["Ø30", 100]]), 10, "a sheet with one whole diameter");
{
  // 60.5 has a point whatever the sheet does with whole numbers.
  const c = sheet("10 x 60.5", [], L);
  c.texts = c.texts.filter((t) => !["120", "70"].includes(t.text));
  dimension(c, [500, 100], [500 + 12.5 * K, 100]);
  c.texts.push(put("12.5", 508, 97));
  asks(c, 10, "a sheet with points only where they are needed", 60.5);
}

// The slot itself is on the sheet, along the length or across it, with round or with square ends, also in pieces.
const X = 100;
const slots = {
  round: [[5, 0], [55, 0], [5, 10], [55, 10]],
  square: [[0, 0], [60, 0], [0, 10], [60, 10]],
  pieces: [[5, 0], [20, 0], [20, 0], [55, 0], [5, 10], [55, 10]],
};
for (const [name, points] of Object.entries(slots)) asks(shape(sheet("10x 60", [], L), points, [X, 260]), 10, `a slot, ${name}`);
const tall = [[0, 0], [0, 80], [60, 0], [60, 80]];
asks(shape(sheet("80x 60", [], L), tall, [X, 290]), 80, "a slot that is longer the other way");
// A pocket with round corners of any radius up to half its width, or with chamfers: its sides are shorter by that at each end.
const pocket = (long, wide, r, [a, b, c, d] = [r, r, r, r]) => [[a, 0], [long - b, 0], [long, b], [long, wide - c], [long - c, wide], [d, wide], [0, wide - d], [0, a]];
for (const r of [0.3, 1, 2, 3, 4, 4.7, 5]) asks(shape(sheet("10x 60", [], L), pocket(60, 10, r), [X, 260]), 10, `a pocket with corners of ${r}`);
asks(shape(sheet("20x 60", [], L), pocket(60, 20, 5), [X, 280]), 20, "a pocket of 20 with corners of 5");
asks(shape(sheet("10x 60", [], L), pocket(60, 10, 0, [3, 0, 0, 0]), [X, 260]), 10, "a pocket with one round corner");
for (const r of [2, 10, 29]) asks(shape(sheet("80x 60", [], L), pocket(60, 80, r), [X, 290]), 80, `a pocket that is longer the other way, corners of ${r}`);
asks(shape(sheet("80x 60", [], L), [[5, 0], [55, 0], [5, 80], [55, 80], [0, 5], [0, 40], [0, 40], [0, 75], [60, 5], [60, 75]], [X, 290]), 80, "the same, a side in pieces");
// On a sheet at 1:10 a groove of 2 is as thin as a line: one side of it is enough to ask.
{
  const c = shape(sheet("2x 600", [], L), [[0, 0], [60, 0]], [X, 260]);
  c.texts = c.texts.map((o) => ({ ...o, text: { 120: "1200", 70: "700" }[o.text] ?? o.text }));
  asks(c, 2, "a groove as thin as a line", 600);
}
// An open shape: one long side and, at an end of it, a short one. `outline` goes through these places in mm; the third number of
// a place is the radius of its corner, or the size of its chamfer when `cut`. Every line meets the next one, as on a real sheet.
const outline = (c, places, move, { closed = true, cut = false } = {}) => {
  const p = places.map(([x, y, r = 0]) => ({ at: [x * K + move[0], move[1] - y * K], r: r * K }));
  const corner = p.map(({ at, r }, i) => {
    const [a, b] = [p.at(i - 1).at, p[(i + 1) % p.length].at].map((o) => [o[0] - at[0], o[1] - at[1]]).map(([x, y]) => [x / Math.hypot(x, y), y / Math.hypot(x, y)]);
    if (!r || (!closed && (i === 0 || i === p.length - 1))) return [at, at];
    const [from, to] = [a, b].map((w) => [at[0] + r * w[0], at[1] + r * w[1]]);
    if (cut) c.lines.push([from, to, false]);
    else {
      // The corners are square: the middle of the round is where the two ways meet again.
      const centre = [at[0] + r * (a[0] + b[0]), at[1] + r * (a[1] + b[1])];
      const [s, t] = [from, to].map((e) => Math.atan2(e[1] - centre[1], e[0] - centre[0]));
      const more = (((t - s) % (2 * Math.PI)) + 2 * Math.PI) % (2 * Math.PI) < Math.PI;
      c.arcs.push({ centre, radius: r, from: more ? s : t, sweep: Math.PI / 2, ends: more ? [from, to] : [to, from], points: [], dash: false });
    }
    return [from, to];
  });
  for (const i of corner.keys()) if ((closed || i < p.length - 1)) c.lines.push([corner[i][1], corner[(i + 1) % p.length][0], false]);
  return c;
};
// The lines that lead from the part to the dimension line at y = 300: `gap` from the part, and `over` beyond the line.
const leading = (c, y, { gap = 1, over = 2, ends = [0, 60] } = {}) => {
  const way = Math.sign(300 - y);
  for (const x of ends) c.lines.push([[X + x * K, y + way * gap * K], [X + x * K, 300 + way * over * K], false]);
  return c;
};
// A plate of 120 x 70 whose upper edge has a notch of 60 x `deep` with inner corners of r and outer ones of `out`.
const notched = (deep, r, out = 0) => [[-30, 0], [90, 0], [90, 70], [60, 70, out], [60, 70 - deep, r], [0, 70 - deep, r], [0, 70, out], [-30, 70]];
const FOOT = 340 + 70 * K;
for (const [r, out, cut] of [[0, 0], [1, 0], [3, 0], [3, 2], [5, 0], [8, 0], [10, 0], [2, 0, true], [4, 3, true]]) {
  const what = `a notch with ${cut ? "chamfers" : "corners"} of ${r} and ${out}`;
  asks(leading(outline(sheet("10x 60", [], L), notched(10, r, out), [X, FOOT], { cut }), 340), 10, what);
  asks(outline(sheet("10x 60", [], L), notched(10, r, out), [X, 304 + 70 * K], { cut }), 10, `${what}, the dimension line inside it`);
  asks(outline(sheet("10x 60", [], L), notched(10, r, out).map(([x, y, s]) => [x, 70 - y, s]), [X, 260], { cut }), 10, `${what}, below the dimension line`);
}
// A step at a corner of the plate, on both sides, and one that is higher than it is long.
for (const r of [0, 3, 8]) for (const turn of [false, true]) {
  const step = [[0, 0], [120, 0], [120, 70], [60, 70], [60, 60, r], [0, 60]].map(([x, y, s]) => [turn ? 60 - x : x, y, s]);
  asks(leading(outline(sheet("10x 60", [], L), step, [X, FOOT]), 340), 10, `a step with a corner of ${r}${turn ? ", at the other end" : ""}`);
}
asks(leading(outline(sheet("80x 60", [], L), [[0, 0], [120, 0], [120, 100], [60, 100], [60, 20, 5], [0, 20]], [X, 580]), 580 - 100 * K), 80, "a step that is longer the other way");
// A flange: its inner side is shorter by the web, its tip can be round.
for (const tip of [0, 2, 5]) asks(leading(outline(sheet("10x 60", [], L), [[0, 0], [10, 0], [10, 40, 3], [60, 40, tip], [60, 50, tip], [0, 50]], [X, 340 + 50 * K]), 340), 10, `a flange with a tip of ${tip}`);
// The long sides run on beyond both ends, and the short ones are round or run on too.
for (const r of [0, 3]) asks(shape(sheet("10x 60", [], L), [[-10, 0], [70, 0], [-10, 10], [70, 10], [0, r], [0, 10 - r], [60, r], [60, 10 - r]], [X, 260]), 10, `long sides that run on, corners of ${r}`);
asks(shape(sheet("10x 60", [], L), [[-10, 0], [70, 0], [-10, 10], [70, 10], [0, -5], [0, 15], [60, -5], [60, 15]], [X, 260]), 10, "four lines that cross");

// The same shapes as filled ones without an outline (#88), also with the dimension line inside.
const full = (c, points, move) => {
  c.fills.push(points.map(([x, y]) => [x * K + move[0], move[1] - y * K]));
  return c;
};
const box = (long, wide) => [[0, 0], [long, 0], [long, wide], [0, wide]];
for (const y of [260, 300 + 5 * K]) asks(full(sheet("10x 60", [], L), box(60, 10), [X, y]), 10, `a filled pocket at ${y}`);
asks(full(sheet("80x 60", [], L), box(60, 80), [X, 290]), 80, "a filled pocket that is longer the other way");
for (const y of [340, 304]) asks(full(sheet("10x 60", [], L), notched(10, 0).map(([a, b]) => [a, b]), [X, y + 70 * K]), 10, `a notch in a filled plate at ${y}`);
sure(full(sheet("10x 60", [], L), box(60, 55), [X, 330 + 55 * K]), 10, "a filled part");
sure(full(sheet("10x 60", [], L), box(60, 12), [X, 260]), 10, "a filled pocket of another width");

// What nobody looks into, a picture of the view, can hold a slot of 60 x 10. A small one, or one beside the dimension, cannot.
{
  const under = (count, ...opaque) => ({ ...sheet(`${count}x 60`, [], L), opaque: opaque.map(([x, y, w, h]) => [X + x * K, 320 + y * K, X + (x + w) * K, 320 + (y + h) * K]) });
  asks(under(10, [-20, 0, 120, 70]), 10, "a picture of the view");
  asks(under(10, [0, 0, 60, 10]), 10, "a picture of the slot alone");
  sure(under(10, [0, 0, 60, 8]), 10, "a picture that is too low for it");
  sure(under(10, [0, 0, 40, 30]), 10, "a picture that ends before the dimension does");
  sure(under(10, [70, 0, 50, 50], [-60, 0, 50, 50]), 10, "pictures beside the dimension");
}

// A hidden notch of 30 x 6 in single strokes of 2 with gaps of 1, its dimension line in it (#88). The arrow touches a stroke that ends
// at both sides in the air, as a leading line does.
for (const middle of [1.2, 2, 3, 4, 4.5]) for (const turn of [false, true]) {
  const c = sheet("6x 60", [], L);
  const at = (x, y) => [X + x * K, 300 + (turn ? -1 : 1) * (y - middle) * K];
  for (let x = 0; x < 60; x += 3) c.lines.push([at(x, 6), at(Math.min(x + 2, 60), 6), false]);
  for (const x of [0, 60]) for (let y = 0; y < 6; y += 3) c.lines.push([at(x, y), at(x, y + 2), false]);
  asks(c, 6, `a hidden notch in strokes, its dimension line ${middle} deep in it`);
}

// Not such a shape: the whole edge of the part, with the lines that lead to the dimension line, whatever their length.
for (let far = 3; far <= 25; far += 1) for (const gap of [0, 1]) for (const n of [2, 4, 8, 12]) {
  // Exactly as far away as the count says, or with leading lines of exactly this length, the page asks.
  if (far !== n && far - gap + 2 !== n) sure(leading(outline(sheet(`${n}x 60`, [], L), [[0, 0], [60, 0], [60, 55], [0, 55]], [X, 300 + (55 + far) * K]), 300 + far * K, { gap }), n, `the edge of a part ${far} from its dimension line, gap ${gap}`);
}
for (const r of [1, 2, 4]) for (const n of [2, 4]) sure(leading(outline(sheet(`${n}x 60`, [], L), [[0, 0, r], [60, 0, r], [60, 55, r], [0, 55, r]], [X, 330 + 55 * K]), 330), n, `a part with round corners of ${r}`);
// The same beside a longer edge, and below a longer dimension line that shares an end.
{
  const c = leading(outline(sheet("10x 60", [], L), [[0, 0], [120, 0], [120, 40], [0, 40]], [X, 330 + 40 * K]), 330);
  dimension(c, [X, 300 - 10 * K], [X + 120 * K, 300 - 10 * K]);
  c.texts.push(put("120", 300, 297 - 10 * K));
  c.lines.push([[X, 330 - K], [X, 298 - 12 * K], false], [[X + 120 * K, 330 - K], [X + 120 * K, 298 - 12 * K], false]);
  sure(c, 10, "two dimension lines above each other");
}
sure(leading(outline(sheet("4x 60", [], L), notched(10, 3), [X, FOOT]), 340), 4, "a notch of another depth");
sure(leading(outline(sheet("20x 60", [], L), notched(6, 1), [X, FOOT + 10]), 350), 20, "a notch that is less than half as deep");
// Not a slot of this size: lines that are shorter, that stand elsewhere, or are another distance apart.
sure(shape(sheet("10x 60", [], L), [[5, 0], [25, 0], [5, 10], [25, 10]], [X, 260]), 10, "a short slot");
sure(shape(sheet("10x 60", [], L), slots.square, [X + 150 * K, 260]), 10, "elsewhere");
sure(shape(sheet("10x 60", [], L), [[0, 0], [60, 0], [0, 12], [60, 12]], [X, 260]), 10, "another width");
// With a point in all lengths the sheet says it by its numbers, whatever is drawn.
sure(shape(point("10x 60.0"), slots.square, [X, 260]), 10, "a sheet with a point in each length and a shape of 10 by 60");

// All sizes with the same number of digits behind the point, and one that ends in a 0: the sheet writes its zeros, and a 2 is no
// size of it (#95). A slot of just these two sides still asks, and so does a sheet that shows less.
const zeros = (t, others) => {
  const c = sheet(t, [], L);
  c.texts = c.texts.map((o) => ({ ...o, text: new Map([["120", "120.25"], ["70", "70.25"]]).get(o.text) ?? o.text }));
  for (const [i, o] of others.entries()) {
    dimension(c, [560, 103 + 40 * i], [560 + 40 * K, 103 + 40 * i]);
    c.texts.push(put(o, 600, 100 + 40 * i));
  }
  return c;
};
{
  const step = (c) => leading(outline(c, [[0, 0], [120, 0], [120, 70], [60, 70], [60, 60, 3], [0, 60]], [X, FOOT]), 340);
  const got = (c, value) => read(c).result.sizes.find((s) => s.value === value && s.count === 10);
  assert.ok(by(got(step(zeros("10x 60.25", ["40.25", "40.15"])), 60.25)), "a step, and no size ends in a 0");
  assert.ok(by(got(step(zeros("10x 60.20", ["40.25", "40.2"])), 60.2)), "a step, and not all have as many digits");
  assert.ok(by(got(step(zeros("10x 60.20", ["40.25", "40"])), 60.2)), "a step, and one whole size");
  assert.deepEqual(got(step(zeros("10x 60.20", ["40.25", "40.15"])), 60.2)?.look, false, "a step on a sheet that writes its zeros");
  assert.ok(by(got(shape(zeros("10x 60.20", ["40.25", "40.15"]), slots.square, [X, 260]), 60.2)), "a slot of these two sides");
}

// The marks in the middle of two holes above each other, at both ends of the dimension, are no short sides (#95): nothing is
// between them.
{
  const c = sheet("20X 60", [], L);
  outline(c, [[-15, 0], [75, 0], [75, 52], [-15, 52]], [X, 320 + 52 * K]);
  for (const x of [0, 60]) for (const y of [16, 36]) {
    const [cx, cy] = [X + x * K, 320 + (52 - y) * K];
    c.arcs.push({ centre: [cx, cy], radius: 4 * K, from: 0, sweep: 2 * Math.PI, ends: [[cx + 4 * K, cy], [cx + 4 * K, cy]], points: [], dash: false });
    c.lines.push([[cx - 5.5 * K, cy], [cx + 5.5 * K, cy], false], [[cx, cy - 5.5 * K], [cx, cy + 5.5 * K], false]);
  }
  sure(leading(c, 320), 20, "holes with marks in their middles");
}

// Nothing shows it: no line, a leader to a hole, a line that the number does not fit or that the count fits too.
{
  const c = sheet("50", [], L);
  c.texts.push(put("2x 60", 600, 300));
  asks(c, 2, "without a line");
}
{
  const got = read(sheet("2x 60", [], H)).result.sizes.find((s) => s.count === 2);
  assert.ok(got.look && by(got), "at a leader");
}
{
  const got = read(sheet("2x 80", [], L)).result.sizes.find((s) => s.value === 80);
  assert.ok(got.look && !got.fits && by(got), "does not fit");
}
asks(sheet("60x 60", [], L), 60, "both fit");

// Hundreds of counts over tens of thousands of lines: the page is read in time, and asks where it did not look at all of them.
{
  const c = { texts: [], lines: [], arcs: [], fills: [], pictures: 0, tooMuch: false };
  for (let i = 0; i < 360; i += 1) {
    const [x, y] = [10 + 90 * (i % 9), 20 + 14 * Math.floor(i / 9)];
    dimension(c, [x, y], [x + 80, y]);
    c.texts.push(put("9x 28", x + 25, y - 1, 5));
  }
  for (let i = 0; i < 40_000; i += 1) {
    const [x, y] = [10 + 90 * (i % 9), (i * 0.0141) % 590];
    c.lines.push(i % 2 ? [[x + 25, y], [x + 55, y], false] : [[x, y], [x, y + 3], false]);
  }
  const start = performance.now();
  const { result } = read(c);
  const took = performance.now() - start;
  assert.ok(result.sizes.length === 360 && result.sizes.every((s) => s.count === 9 && s.look), "a count of many asks");
  assert.ok(took < 12_000, `360 counts over 40000 lines: ${Math.round(took)} ms`);
}

console.log("a count before a length: ok");
