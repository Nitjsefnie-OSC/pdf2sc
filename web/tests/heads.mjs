// Arrow heads that lie a little crooked, because the file rounds its places (#41). The small pages are made here, in
// points, y down. Original code.
// Usage: node web/tests/heads.mjs <built page>

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const { readPage } = await import(pathToFileURL(resolve(process.argv[2], "read.js")).href);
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
console.log("The heads of the arrows: all as they should be.");
