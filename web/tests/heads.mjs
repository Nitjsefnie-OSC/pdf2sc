// Arrow heads that lie a little crooked, because the file rounds its places (#41), and short and wide ones (#40). The small pages are made here, in
// points, y down. Original code.
// Usage: node web/tests/heads.mjs <built page>

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const load = (name) => import(pathToFileURL(resolve(process.argv[2], name)).href);
const [{ readPage }, { arrowsOf }, { shapesNear }] = [await load("read.js"), await load("read-lines.js"), await load("read-near.js")];
const EM = 10;
const W = 600;
const text = (t, x, y) => ({ text: t, at: [x, y], along: [1, 0], width: 0.52 * EM * t.length, height: EM });
// A filled head with its tip at (x, y), its back `long` behind it along u and `wide` across, one corner off by `slip`.
const head = ([x, y], u, long, wide, slip = 0) => [[x, y], [x - long * u, y + wide / 2 + slip], [x - long * u, y - wide / 2]];
const both = (...parts) => Object.fromEntries(["lines", "arcs", "fills", "texts"].map((k) => [k, parts.flatMap((p) => p[k] ?? [])]));
const turned = (c) => {
  const t = ([x, y]) => [y, W - x];
  return { ...c, lines: c.lines.map((l) => l.map(t)), fills: c.fills.map((f) => f.map(t)), texts: c.texts.map((o) => ({ ...o, at: t(o.at), along: [0, -1] })) };
};
const page = (c, turn = false) => readPage({ pictures: 0, unseen: 0, comments: [], ...(turn ? turned(c) : c) }, turn ? { width: 400, height: W } : { width: W, height: 400 });
const said = (got) => got.sizes.map((s) => [s.text, s.points.length, s.fits, s.look]).sort((a, b) => a[0] - b[0]);

// A level dimension from x0 to x1 with a gap for its number. `from`: where its line begins, at the tip or at the back.
const level = (t, x0, x1, y, { long = 9.3, wide = 2.9, slip = 0, from = 0, top = 20 } = {}) => {
  const [m, w] = [(x0 + x1) / 2, 0.26 * EM * t.length];
  return {
    lines: [[[x0, top], [x0, y + 5]], [[x1, top], [x1, y + 5]], [[x0 + from, y], [m - w - 3, y]], [[m + w + 3, y], [x1 - from, y]]],
    fills: [head([x0, y], -1, long, wide, slip), head([x1, y], 1, long, wide, -slip)], texts: [text(t, m - w, y + 3.5)],
  };
};
const three = (how) => both(level("60", 50, 170, 60, how), level("120", 50, 290, 100, how), level("250", 50, 550, 140, how));
const all = [["60", 2, true, false], ["120", 2, true, false], ["250", 2, true, false]];

for (const turn of [false, true]) for (const slip of [-0.1, -0.05, 0, 0.05, 0.1]) for (const from of [0, 9.3]) {
  assert.deepEqual(said(page(three({ slip, from }), turn)), all, `long lines whose heads are off by ${slip}, from ${from}${turn ? ", turned" : ""}`);
}

// A slanted line of 400 points whose places all have one digit.
for (const a of [0.3, 0.7, 1.1]) {
  const [u, v] = [Math.cos(a), Math.sin(a)];
  const one = (p) => p.map((x) => Math.round(10 * x) / 10);
  const at = (s, t = 0) => one([60 + s * u - t * v, 20 + s * v + t * u]);
  const long = a > 1 ? 380 : 400;
  const got = page({
    arcs: [], lines: [[at(0), at(long)], [at(0, -20), at(0, 5)], [at(long, -20), at(long, 5)]],
    fills: [[at(0), at(9.3, 1.45), at(9.3, -1.45)], [at(long), at(long - 9.3, 1.45), at(long - 9.3, -1.45)]],
    texts: [{ text: String(long), at: at(long / 2 - 8, -3), along: [u, v], width: 15.6, height: EM }],
  });
  assert.equal(got.sizes[0].points.length, 2, `a slanted line of ${long} points at ${a}`);
}

// Another line at the tip, longer than the dimension line, does not turn the head: an edge that goes off at an angle, and
// one that is nearly level but does not run into the tip.
for (const [what, line] of [["an edge from the tip", [[50, 100], [450, 300]]], ["a line nearly level, beside the tip", [[45, 100.35], [449, 107.4]]]]) {
  assert.deepEqual(said(page(both(three({}), { lines: [line] }))).map((s) => s.slice(0, 3)), all.map((s) => s.slice(0, 3)), what);
}
// Heads as wide as twice their length, 90 degrees at the tip, up to those that were known before.
for (const turn of [false, true]) for (const wide of [3, 4, 6, 7]) for (const from of [0, 3]) {
  assert.deepEqual(said(page(three({ long: 3, wide, from }), turn)), all, `heads 3 long and ${wide} wide, from ${from}${turn ? ", turned" : ""}`);
}
// A place too narrow for its arrows: they point at each other from outside.
{
  const c = both(three({ long: 3, wide: 6 }), {
    lines: [[[300, 180], [300, 225]], [[310, 180], [310, 225]], [[278, 220], [300, 220]], [[310, 220], [332, 220]]],
    fills: [head([300, 220], 1, 3, 6), head([310, 220], -1, 3, 6)], texts: [text("5", 335, 223.5)],
  });
  assert.deepEqual(said(page(c)), [["5", 2, true, false], ...all], "short and wide heads from outside");
}
// A leader with such a head.
{
  const round = { centre: [200, 200], radius: 40, from: 0, sweep: 2 * Math.PI, ends: [[240, 200], [240, 200]], dash: false };
  const got = page({ arcs: [round], lines: [[[240, 200], [300, 200]]], fills: [head([240, 200], -1, 3, 6)], texts: [text("Ø80", 303, 203.5)] });
  assert.deepEqual(got.sizes.map((s) => [s.text, s.points.length]), [["Ø80", 3]], "a leader with a short and wide head");
}
// Other small triangles are no arrows: without a line into the middle of the back, or with nothing at the tip.
const bare = (c) => page(both(three({}), c)).others.filter((o) => o.why === "line").length;
const posts = [[[300, 180], [300, 225]], [[400, 180], [400, 225]]];
const heads = [head([300, 220], -1, 3, 6), head([400, 220], 1, 3, 6)];
assert.equal(bare({ lines: [...posts, [[303, 220], [397, 220]]], fills: heads }), 1, "with both they are arrows, and their line has no number");
assert.equal(bare({ lines: [...posts, [[303, 222.5], [397, 222.5]]], fills: heads }), 0, "a line at a corner of the back");
assert.equal(bare({ lines: [[[303, 220], [397, 220]]], fills: heads }), 0, "nothing at the tip");
const outline = heads.flatMap(([a, b, c]) => [[a, b], [b, c], [c, a]]);
assert.equal(bare({ lines: [[[303, 220], [397, 220]], ...outline], fills: heads }), 0, "only its own outline at the tip");
assert.equal(bare({ lines: [...posts, [[303, 220], [397, 220]], ...outline], fills: heads }), 1, "with an outline, and a line at the tip");

// The round line of an angle ends in such a head too, but only where a side of the angle is touched.
const angle = (sides) => {
  const at = (r, a) => [150 + r * Math.cos(a), 300 - r * Math.sin(a)];
  const tip = (a, u) => { // on the round line at `a`, pointing the way u; the back lies on the round line too
    const [t, b] = [at(60, a), at(60, a - (3 * u) / 60)];
    const [x, y] = [(t[0] - b[0]) / 3, (t[1] - b[1]) / 3];
    return [t, [b[0] - 3 * y, b[1] + 3 * x], [b[0] + 3 * y, b[1] - 3 * x]];
  };
  return page({
    arcs: [{ centre: [150, 300], radius: 60, from: -1, sweep: 1, ends: [at(60, 1), at(60, 0)], dash: false }],
    lines: sides ? [[at(4, 0), at(66, 0)], [at(4, 1), at(66, 1)]] : [], fills: [tip(0, -1), tip(1, 1)], texts: [text("57.3°", 208, 270)],
  }).sizes.map((s) => [s.kind, s.points.length, s.fits]);
};
assert.deepEqual(angle(true), [["angle", 3, true]], "an angle with short and wide heads");
assert.deepEqual(angle(false), [["angle", 0, null]], "two triangles on a round without sides");

// The outline of a filled head is no sign before the number that stands beside it.
{
  const [a, b] = [head([310, 220], -1, 8, 3), head([300, 220], 1, 8, 3)];
  const edges = [a, b].flatMap(([p, q, r]) => [[p, q], [q, r], [r, p]]);
  const c = { lines: [[[300, 180], [300, 225]], [[310, 180], [310, 225]], [[278, 220], [300, 220]], [[310, 220], [322, 220]], ...edges], fills: [a, b], texts: [text("5", 325, 223.5)] };
  assert.deepEqual(said(page(both(three({}), c))), [["5", 2, true, false], ...all], "a number right behind an outlined head");
  // Without the filled head the same three lines are a sign that nobody knows.
  assert.deepEqual(said(page(both(three({}), { ...c, fills: [b] })))[0][3], true, "a triangle that is not filled");
}

const count = (lines) => arrowsOf({ lines, arcs: [], fills: heads }, shapesNear({ lines, arcs: [], fills: heads })).arrows.length;
assert.deepEqual([count([...posts, [[303, 220], [397, 220]]]), count(posts), count([...posts, [[303, 222.5], [397, 222.5]]])], [2, 0, 0], "a wide triangle without a line into the middle of its back");

// A sheet with numbers and not one dimension line says so: the arrows can have a form that the page does not know.
const many = (n) => ({ lines: [[[20, 20], [580, 20]]], texts: Array.from({ length: n }, (_, i) => text(String(11 + i), 30 + 60 * (i % 9), 60 + 60 * Math.floor(i / 9))) });
for (const n of [6, 40]) assert.ok(page(both(many(n))).tell.some((t) => t.startsWith("The page found no dimension line")), `${n} numbers without a dimension line`);
assert.ok(!page(three({})).tell.some((t) => t.startsWith("The page found no dimension line")), "a sheet with dimension lines");
console.log("The heads of the arrows: all as they should be.");
