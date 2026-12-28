// Limits on a crowded page, and what lies far outside of the page (#23). Which two numbers are the limits of one size, with
// the rows of other dimensions close by; a wrong one is never without a mark. The pages are made here, in points, y
// down. Original code.
// Usage: node web/tests/limits.mjs <built page>

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const { readPage } = await import(pathToFileURL(resolve(process.argv[2], "read.js")).href);
const PAGE = { width: 600, height: 400 };
const text = (t, x, y, height = 14) => ({ text: t, at: [x, y], along: [1, 0], width: 0.52 * height * t.length, height });
const arrow = ([x, y], u) => [[x, y], [x - 8 * u, y + 1.4], [x - 8 * u, y - 1.4]];
// A level dimension from x0 to x1 at y, between two upright lines, with its texts: [text, x, y].
const level = (x0, x1, y, ...texts) => ({
  lines: [[[x0, 20], [x0, y + 5]], [[x1, 20], [x1, y + 5]], [[x0 + 8, y], [x1 - 8, y]]],
  fills: [arrow([x0, y], -1), arrow([x1, y], 1)], texts: texts.map((t) => text(...t)),
});
const MM = { texts: [text("DIMENSIONS IN MM", 40, 390, 10)] };
const SCALE = [MM, level(50, 250, 330, ["100", 130, 327]), level(300, 400, 330, ["50", 340, 327])]; // 0.5 for a point
const page = (...parts) => readPage({ ...Object.fromEntries(["lines", "arcs", "fills", "texts"].map((k) => [k, parts.flatMap((p) => p[k] ?? [])])), pictures: 0, unseen: 0, comments: [] }, PAGE);
const marked = (s) => s.look || s.fits === false || !s.points.length;
const said = (got, less = ["50", "100"]) => got.sizes.filter((s) => !less.includes(s.text)).map((s) => [s.text, s.tolerance?.upper ?? null, s.tolerance?.lower ?? null, s.points[0]?.[1] ?? null]).sort((a, b) => a[0].localeCompare(b[0]));

let count = 0;
function check(name, body) {
  count += 1;
  try {
    body();
  } catch (e) {
    e.message = `${name}: ${e.message}`;
    throw e;
  }
}

const around = level(100, 140.2, 150, ["20.10", 102, 147], ["20.05", 102, 163]);
check("limits above and below their line, with a close row on both sides", () => {
  const got = page(...SCALE, around, level(40, 200, 129, ["80", 60, 126]), level(100, 140.04, 187, ["20.02", 102, 184]));
  assert.deepEqual(said(got), [["20.02", null, null, 187], ["20.10", 0, -0.05, 150], ["80", null, null, 129]]);
  assert.ok(marked(got.sizes.find((s) => s.text === "20.10")));
});
for (const y of [122, 125, 128, 172, 175, 178]) check(`and with one row ${Math.abs(150 - y)} points ${y < 150 ? "above" : "below"}`, () => {
  assert.deepEqual(said(page(...SCALE, around, level(40, 200, y, ["80", 150, y - 3]))), [["20.10", 0, -0.05, 150], ["80", null, null, y]]);
});
check("a limit that could also belong to the next dimension: all of these sizes are marked", () => {
  const got = page(...SCALE, around, level(100, 140, 178, ["20.00", 102, 175]));
  assert.deepEqual(said(got), [["20.00", null, null, 178], ["20.10", 0, -0.05, 150]]);
  assert.ok(got.sizes.filter((s) => s.text.startsWith("20")).every((s) => s.look && s.hints.some((h) => h.includes("which of these numbers"))));
});
check("two limits above their line, right below the line of another size", () => {
  const got = page(...SCALE, level(100, 214, 150, ["57.00", 140, 147]), level(260, 374, 180, ["57.39", 300, 161], ["57.28", 300, 177]), level(100, 214.6, 180.5, ["57.30", 140, 161.5], ["57.20", 140, 177.5]));
  for (const s of got.sizes.filter((x) => /^57\.[023]/.test(x.text))) assert.ok(marked(s), s.text);
  assert.ok(!got.sizes.some((s) => ["57.28", "57.20"].includes(s.text)));
});
check("rows of plain numbers stay sizes of their own, without a mark", () => {
  const got = page(...SCALE, ...[100, 121, 142].map((y, i) => level(100, 260 + 2 * i, y, [`${80 + i}.00`, 160, y - 3])));
  assert.deepEqual(said(got).map(([t]) => t), ["80.00", "81.00", "82.00"]);
  assert.ok(got.sizes.every((s) => !marked(s)));
});

check("the number of the next dimension of a chain does not take the line, also when one line goes on through both", () => {
  const chain = [level(100, 180, 122, ["40.00", 122, 119]), level(180, 260, 122, ["40.02", 202, 119]), { lines: [[[100, 122], [260, 122]]] }];
  assert.deepEqual(said(page(...SCALE, level(100, 180.2, 100, ["40.10", 122, 97]), ...chain)).map(([t, , low, y]) => [t, low, y]), [["40.00", null, 122], ["40.02", null, 122], ["40.10", null, 100]]);
});

// From the review of #24: numbers that stand far over their lines, and what is left of points 3 and 4 of #23.
const asks = (got, ...names) => names.forEach((t) => assert.ok(got.sizes.find((s) => s.text === t)?.look, t));
check("two limits around their line, the upper one right below the line of another size", () => {
  const got = page(...SCALE, level(136, 256, 165.5, ["60.00", 178, 159.5]), level(128, 249, 184, ["60.50", 178, 178], ["60.45", 178, 200]));
  assert.deepEqual(said(got), [["60.00", null, null, 165.5], ["60.50", 0, -0.05, 184]]);
  asks(got, "60.00", "60.50");
});
check("two sizes that stand equally far over their own lines are not two limits", () => {
  const got = page(...SCALE, level(73.3, 287.8, 181.1, ["107.26", 184.3, 173.2]), level(91.8, 285.3, 199.1, ["96.75", 198.6, 191.3]));
  assert.deepEqual(said(got), [["107.26", null, null, 181.1], ["96.75", null, null, 199.1]]);
  asks(got, "107.26", "96.75");
});
check("two limits 8 points above and below their line", () => {
  assert.deepEqual(said(page(...SCALE, level(100, 164.4, 150, ["32.20", 114, 142], ["32.18", 114, 168]), level(80, 144.8, 194, ["32.40", 94, 186]))), [["32.20", 0, -0.02, 150], ["32.40", null, null, 194]]);
});
check("two limits whose bar goes on into the line of a neighbour", () => {
  const got = page(MM, { lines: [[[130, 100], [170, 100]], [[100, 100], [130, 100]]], fills: [arrow([100, 100], -1)] }, level(128, 168.2, 122, ["20.10", 132, 96], ["20.05", 132, 114]));
  assert.deepEqual(said(got), [["20.10", 0, -0.05, 122]]);
  asks(got, "20.10");
});
for (const n of [6, 12]) check(`two short sizes whose lines are in ${n} pieces are two sizes`, () => {
  const short = (t, x0, x1, y) => ({
    lines: [[[x0, 20], [x0, y + 5]], [[x1, 20], [x1, y + 5]], [[x0 - 16, y], [x1 + 10, y]], ...Array.from({ length: n }, (_, i) => [[x1 + 10 + (40 / n) * i, y], [x1 + 10 + (40 / n) * (i + 1), y]])],
    fills: [arrow([x0, y], 1), arrow([x1, y], -1)], texts: [text(t, x1 + 12, y - 4)],
  });
  assert.deepEqual(said(page(MM, short("1.635", 100, 104.6, 122), short("1.768", 98, 103, 100))), [["1.635", null, null, 122], ["1.768", null, null, 100]]);
});
check("a number that took the line of another one, which has none now, is marked too", () => {
  // 91.63 stands nearer to the line above it than to its own.
  const got = page(MM, level(139.2, 321.9, 148.4, ["91.35", 210, 140.4]), level(216, 399.2, 170.6, ["91.63", 285, 162.6]), level(50, 250, 330, ["100", 130, 327]), level(300, 400, 330, ["50", 340, 327]));
  for (const s of got.sizes) assert.ok(marked(s) || Math.abs(s.points[0][1] - { 100: 330, 50: 330, 91.35: 148.4, 91.63: 170.6 }[s.text]) < 0.1, s.text);
});
check("a shift through three rows: each number took the line of the one above it", () => {
  const rows = [[57.6, 281.3, 112.2, "111.84"], [140.5, 363.1, 134.8, "111.31"], [249.3, 471.9, 154.8, "111.29"]];
  for (const up of [6, 7, 8]) {
    const got = page(MM, ...rows.map(([x0, x1, y, t]) => level(x0, x1, y, [t, (x0 + x1) / 2 - 22, y - up])));
    for (const s of got.sizes) assert.ok(marked(s) || Math.abs(s.points[0][1] - rows.find(([, , , t]) => t === s.text)[2]) < 0.1, `${s.text}, ${up} points over the line`);
  }
});
check("many numbers on one spot do not make the page slow", () => {
  const many = Array.from({ length: 1000 }, (_, i) => text((10 + i / 100).toFixed(2), 100 + (i % 30) * 2, 100 + Math.floor(i / 30) * 1.8));
  const start = performance.now();
  page(MM, { texts: many });
  assert.ok(performance.now() - start < 10_000, `${performance.now() - start}`);
});

// Random crowded pages: rows 20 to 50 points apart, a third of the sizes with limits, of three kinds.
let seed = 23;
const chance = () => (seed = (seed * 48_271) % 2_147_483_647) / 2_147_483_647;
const from = (a, b) => a + (b - a) * chance();
const LIMITS = {
  beside: (x, y, w, low, less) => [["+0.10", x + w + 2, y - 10, 11], [`-${less}`, x + w + 2, y - 0.5, 11]],
  above: (x, y, w, low) => [[low, x, y - 3]],
  "above and below": (x, y, w, low) => [[low, x, y + 13]],
};
function sheet(kind) {
  const rows = [];
  let y = from(50, 70);
  for (let i = 0; i < 5; i += 1) {
    // Half of the rows are nearly as long as the one before.
    const wide = Math.round(100 * (i && chance() < 0.5 ? rows.at(-1).value * from(0.985, 1.015) : from(30, 120))) / 100;
    const [x0, t] = [from(20, 570 - 2 * wide), wide.toFixed(2)];
    const [x, w] = [x0 + wide - 0.26 * 14 * t.length, 0.52 * 14 * t.length];
    const less = chance() < 1 / 3 ? (Math.ceil(from(0, 10)) / 100).toFixed(2) : null;
    // Rows whose texts would lie on each other are farther apart.
    y += less && kind === "above" ? 17 : 0;
    const up = less && kind === "above" ? 16 : 0;
    rows.push({ value: wide, x0, y, low: less && [kind === "beside" ? 0.1 : 0, -Number(less)], part: level(x0, x0 + 2 * wide, y, [t, x, y - 3 - up], ...(less ? LIMITS[kind](x, y, w, (wide - less).toFixed(2), less) : [])) });
    y += from(less && kind === "above and below" ? 28 : 20, 50);
  }
  return rows;
}
const near = (a, b) => Math.abs(a - b) < 0.1;
for (const [kind, least] of [["beside", 1], ["above", 0.98], ["above and below", 0.995]]) check(`limits ${kind}: on random crowded pages nothing wrong is without a mark`, () => {
  let [all, right] = [0, 0];
  for (let i = 0; i < 400; i += 1) {
    const rows = sheet(kind);
    const got = page(MM, ...rows.map((r) => r.part));
    const is = (s, r) => Math.abs(s.value - r.value) < 1e-6 && s.points.length === 2 && near(s.points[0][1], r.y) && s.points.some((p) => near(p[0], r.x0)) && (s.tolerance?.upper ?? null) === (r.low?.[0] ?? null) && (s.tolerance?.lower ?? null) === (r.low?.[1] ?? null);
    for (const s of got.sizes) assert.ok(marked(s) || rows.some((r) => is(s, r)), `page ${i}: ${s.text} is wrong, without a mark`);
    all += rows.length;
    right += rows.filter((r) => got.sizes.some((s) => is(s, r))).length;
  }
  assert.ok(right >= least * all, `${right} of ${all}`);
});

// What lies far outside of the page: it would take all the time and memory, and nobody sees it.
const FAR = {
  "a filled shape with a corner far out": { fills: [[[1e19, 10], [1e19, 20], [30, 10]]] },
  "a level line that goes far out on both sides": { lines: [[[-9e11, 105], [9e11, 105]]] },
  "an upright line far out": { lines: [[[1e19, 10], [1e19, 200]]] },
  "a line from the page to far out": { lines: [[[300, 200], [1e19, 1e18]]] },
  "a round far out": { arcs: [{ centre: [1e19, 1e19], radius: 50, from: 0, sweep: 6.28, ends: [[1e19, 1e19], [1e19, 1e19]], dash: false }] },
  "a text far out": { texts: [text("12.5", 1e19, 1e19)] },
  "a text that is far too wide": { texts: [{ ...text("12.5", 100, 200), width: 1e19 }] },
  "places that are no numbers": { lines: [[[NaN, 10], [20, Infinity]]], fills: [[[NaN, 1], [2, 2], [3, 9]]] },
};
const two = [...SCALE, level(100, 140.2, 100, ["20.10", 102, 97])];
const plain = page(...two);
for (const [name, part] of Object.entries(FAR)) check(`${name} is left out`, () => {
  const start = performance.now();
  const got = page(...two, part);
  assert.ok(performance.now() - start < 2000);
  assert.deepEqual(got.sizes, plain.sizes);
  // A text is not left out in silence.
  assert.equal(got.tell.some((t) => t.includes("far outside of the page are not read (1)")), Boolean(part.texts));
});
check("what lies a little outside of the page stays", () => {
  const got = page(...two, level(500, 700, 250, ["100.0", 540, 247]), { texts: [text("A WORD", 620, 200)] });
  assert.ok(got.sizes.some((s) => s.text === "100.0"));
  assert.ok(!got.tell.some((t) => t.includes("far outside")));
});
// A fraction in small digits with a slanted line (#49), as the script of the issue writes it: its whole number, the number
// above, the one below, what stands behind it, and more lines. `em`: how large its digits are; `gap`: behind the whole number.
const INCHES = [{ texts: [text("DIMENSIONS IN INCHES", 40, 390, 10)] }, level(50, 250, 330, ["4.00", 130, 327]), level(300, 400, 330, ["2.00", 340, 327])]; // 0.02 for a point
function small(x, y, whole, up, low, behind = "", more = [], em = 6, gap = 0) {
  const at = x + 5.2 * whole.length + gap;
  const under = at + 1.5 + (3.4 / 6) * em * up.length;
  const texts = [[whole, x, y, 10], [up, at, y - 3.7, em], [low, under, y + 0.2, em], [behind, under + (3.1 / 6) * em * low.length + (behind.length > 1 ? 2.8 : 0), y + 0.2, 10]].filter(([t]) => t);
  return { texts: texts.map((t) => text(...t)), lines: [[[under - 3, y + 0.5], [under + 1.5, y - 8.5]], ...more.map((l) => l.map(([u, v]) => [at + u, y + v]))] };
}
const inches = (...parts) => page(...INCHES, ...parts).sizes.filter((s) => !["4.00", "2.00"].includes(s.text));
const round = (d) => ({ lines: [[[200 + 25 * d, 200], [307, 200]]], fills: [arrow([200 + 25 * d, 200], -1)], arcs: [{ centre: [200, 200], radius: 25 * d, from: 0, sweep: 2 * Math.PI, ends: [[200 + 25 * d, 200], [200 + 25 * d, 200]], dash: false }] });
check("a thread with a fraction in small digits is one note", () => {
  const thread = small(310, 203.5, "1", "1", "4", "- 7 UNC 2B");
  // Some programs write the lower number and the words behind it as one text.
  const joined = { ...thread, texts: [...thread.texts.slice(0, 2), { ...thread.texts[2], text: "4 - 7 UNC 2B", width: 54 }] };
  for (const callout of [thread, joined]) assert.deepEqual(inches(round(1.25), callout).map((s) => [s.kind, s.about, s.text]), [["note", "thread", "1 1/4 - 7 UNC 2B"]]);
});
for (const [whole, up, low, behind, value] of [["2", "1", "2", "", 2.5], ["2", "1", "2", '"', 2.5], ["", "3", "4", "", 0.75], ["1", "11", "16", '"', 1.6875]]) {
  check(`a length ${whole} ${up}/${low}${behind} in small digits`, () => {
    const got = inches(level(100, 100 + 50 * value, 150), small(103, 147, whole, up, low, behind));
    assert.deepEqual(got.map((s) => [s.kind, s.value, s.fits, s.look]), [["length", value, true, false]]);
  });
}
check("a diameter with a fraction in small digits", () => {
  const got = inches(round(1.5), small(310, 203.5, "\u00d81", "1", "2"));
  assert.deepEqual(got.map((s) => [s.kind, s.value, s.fits, s.look]), [["diameter", 1.5, true, false]]);
});
check("another line through such a fraction: it asks", () => {
  const [got, ...more] = inches(level(100, 225, 150), small(103, 147, "2", "1", "2", "", [[[-2, -8], [8, 1]]]));
  assert.deepEqual([got.look, more], [true, []]);
});
// The digits can be nearly as large as the whole number, or as large (#49).
for (const em of [8.5, 10]) check(`a fraction in digits of ${em} points behind a number of 10`, () => {
  const thread = inches(round(1.25), small(310, 203.5, "1", "1", "4", "- 7 UNC 2B", [], em));
  assert.deepEqual(thread.map((s) => [s.about, s.text, s.look]), [["thread", "1 1/4 - 7 UNC 2B", false]]);
  const length = inches(level(100, 225, 150), small(103, 147, "2", "1", "2", "", [], em));
  assert.deepEqual(length.map((s) => [s.kind, s.value, s.fits, s.look]), [["length", 2.5, true, false]]);
});
// Whatever stands between them, 1 and 1/4 are never 11/4, and nothing is sure that has lost its 1.
for (const em of [6, 8.5, 10]) for (const gap of [-4, -3, -2, 5, 6, 7, 8]) check(`a number ${gap} points before a fraction in digits of ${em}`, () => {
  const thread = inches(round(1.25), small(310, 203.5, "1", "1", "4", "- 7 UNC 2B", [], em, gap));
  const length = inches(level(100, 225, 150), small(103, 147, "2", "1", "2", "", [], em, gap));
  const wrong = [...thread, ...length].filter((s) => /\d\d\//.test(s.text) || (!s.look && s.points.length && !["1 1/4 - 7 UNC 2B", "2 1/2"].includes(s.text)));
  assert.deepEqual(wrong.map((s) => [s.text, s.look]), []);
});
check("a line through the fraction of a thread: it asks too", () => {
  const through = (parts) => inches(round(1.25), parts).map((s) => [s.about, s.text, s.look, s.hints.some((h) => h.includes("through the bar of this fraction"))]);
  const asked = [["thread", "1 1/4 - 7 UNC 2B", true, true]];
  assert.deepEqual(through(small(310, 203.5, "1", "1", "4", "- 7 UNC 2B", [[[-2, -8], [8, 1]]])), asked);
  // The same with a level bar.
  const texts = [text("1", 310, 203.5, 10), text("1", 317, 199, 6), text("4", 317, 207, 6), text("- 7 UNC 2B", 324, 203.5, 10)];
  const bar = [[316, 200.5], [321.5, 200.5]];
  assert.deepEqual(through({ texts, lines: [bar] }), [["thread", "1 1/4 - 7 UNC 2B", false, false]]);
  assert.deepEqual(through({ texts, lines: [bar, [[318.5, 190], [318.5, 212]]] }), asked);
  // A sign or a count before it changes nothing.
  assert.deepEqual(through(small(310, 203.5, "2X ", "3", "4", "- 10 UNC", [[[-2, -8], [8, 1]]])).map(([about, , ...rest]) => [about, ...rest]), [["thread", true, true]]);
});
check("what is not clearly such a fraction is none, or asks", () => {
  const none = (name, ...parts) => {
    const got = inches(...parts);
    assert.ok(got.length && got.every((s) => s.look || !s.points.length) && !got.some((s) => /[/]/.test(s.text)), `${name}: ${JSON.stringify(got.map((s) => [s.text, s.look]))}`);
  };
  const long = level(100, 225, 150);
  none("behind 1.5", long, small(103, 147, "1.5", "1", "2"));
  none("no line", long, { texts: small(103, 147, "2", "1", "2").texts });
  none("4/1", long, small(103, 147, "2", "4", "1"));
  const flat = small(103, 147, "2", "1", "2");
  none("a line that lies", long, { ...flat, lines: [[[104, 144], [118, 143]]] });
  none("a line that leans to the left", long, { ...flat, lines: flat.lines.map(([[a, b], [c, d]]) => [[c, b], [a, d]]) });
});
console.log(`limits on crowded pages, and what lies far outside of the page: ${count} checks ok`);
