// A flat outline from a picture to its true corners (#31), on drawings that are painted here. Each size in turn is taken
// away, blurred, or stands wrong: the same part has to come out, or a question. A value that is wrong and that nobody
// asked about is the worst fault, so it is looked for each time. Original code.
// Run: node web/tests/flat.mjs <built page> [gone|bare|blurred|wrong|few|file|others] [--say] [--write]
// --write: puts the file of the plate into format/examples, for the tests of the plugin.

import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { problems, read as readWork, write } from "../../format/check.js";
import { fileOf } from "../page/flat-file.js";
import { readFlat } from "../page/flat.js";
import { begin, settle } from "../page/flat-state.js";
import { area, paint, PLATE } from "./flat-paint.mjs";
import { person } from "./flat-person.mjs";
import { recognizer } from "./recognizer.mjs";

const [dir = "target/web-page", only] = process.argv.slice(2).filter((a) => !a.startsWith("--"));
const schema = async (n) => JSON.parse(await readFile(new URL(`../../format/pdf2sc-${n}.schema.json`, import.meta.url), "utf8"));
const schemas = { 1: await schema(1), 2: await schema(2) };
globalThis.document = { getElementById: () => null };
const { newWork } = await import(pathToFileURL(resolve(dir, "work.js")).href);
const EXAMPLE = new URL("../../format/examples/flat-plate.pdf2sc.json", import.meta.url);
const say = process.argv.includes("--say");
// The example with each point in one line: files here stay under 400 lines.
const short = (text) => text.replace(/\[\s+([-\d.]+),\s+([-\d.]+)\s+\]/g, "[$1, $2]");
const recognize = await recognizer(dir);
const down = (corners) => {
  const top = Math.max(...corners.map(([, y]) => y));
  const left = Math.min(...corners.map(([x]) => x));
  return corners.map(([x, y]) => [x - left, top - y]);
};
// The part with other sizes: `by(size, i)` gives what is there instead, or null for nothing.
const other = (part, by) => ({ ...part, sizes: part.sizes.map(by).filter(Boolean) });
const but = (part, i, change) => other(part, (s, k) => (k === i ? change && { ...s, ...change } : s));
// Without the angle there is exactly one size too many.
const ONE_OVER = but(PLATE, 9, null);
const PARTS = [["two over", PLATE], ["one over", ONE_OVER]];
const NEEDED = [0, 5]; // nothing repeats these two sizes

const read = (part) => {
  const { pic } = paint(part);
  const flat = { ...readFlat(pic, recognize), page: { width: pic.w, height: pic.h, unit: "px" } };
  assert.equal(flat.state, "outline", `declined: ${flat.why}`);
  return flat;
};

// Reads it, plays the person, and compares each corner with the true part. Gives the questions.
function run(part, what) {
  const flat = read(part);
  const { asked, wrong, now, state } = person(flat, down(part.corners));
  if (say) console.log(what, "|", asked.join() || "-", "|", now.list.filter((r) => r.how !== "read").map((r) => `${r.id} ${r.how} ${r.text}${r.reason ? ` = ${r.reason}` : ""}`).join("; "));
  assert.deepEqual(wrong, [], `${what}: ${asked}`);
  assert.ok(now.done, `${what}: not done`);
  const is = now.corners.map((c) => c.map((s) => s.value));
  // A slope of 24 by 24 stands there as 33.94.
  down(part.corners).forEach((want, i) => want.forEach((v, k) => assert.ok(Math.abs(v - is[i][k]) < 0.02, `${what}: corner ${i} is at ${is[i]}, not ${want}`)));
  assert.ok(Math.abs(area(is) - area(part.corners)) < 2, `${what}: area ${area(is)}`);
  return { asked, flat, state, now };
}

// The file that the page saves for it, checked against docs/format.md.
function fileFor({ flat, state, now }) {
  let n = 0;
  const key = () => (n += 1).toString(16).padStart(16, "0");
  const { work, wrong } = fileOf(newWork({ sha256: "0".repeat(64), kind: "png", pages: 1 }, 1, flat.page), state, now, { value: 10, text: "10" }, key);
  assert.equal(wrong, undefined);
  assert.deepEqual(problems(work, schemas), []);
  assert.deepEqual(readWork(new TextEncoder().encode(write(work)), schemas).file, work);
  return work;
}

const each = (change, name, check) => {
  let quiet = 0;
  let all = 0;
  for (const [over, part] of PARTS) part.sizes.forEach((size, i) => {
    const what = `${over}, size ${i + 1} ${name}`;
    const by = typeof change === "function" ? change(size, i) : change;
    if (by === undefined) return;
    const { asked } = run(but(part, i, by), what);
    check(asked, i, what);
    all += 1;
    quiet += asked.length === 0;
  });
  return `${all} drawings, ${quiet} without a question`;
};
// What others repeat is worked out without a word; what nothing repeats is asked, once.
const repeated = (asked, i, what) => assert.deepEqual(asked, NEEDED.includes(i) ? ["missing"] : [], what);
const told = (asked, i, what) => assert.equal(asked.length, 1, `${what}: ${asked}`);
const valueOf = ({ x, y, long, angle }) => {
  const c = PLATE.corners;
  if (angle !== undefined) return 135;
  const [p, q] = (x ?? y ?? long).map((i) => c[i]);
  return x ? Math.abs(p[0] - q[0]) : y ? Math.abs(p[1] - q[1]) : Math.hypot(p[0] - q[0], p[1] - q[1]);
};

const groups = {
  gone: () => each(null, "gone", repeated),
  bare: () => each({ hide: "number" }, "without its number", repeated),
  blurred: () => each({ hide: "smear" }, "blurred", repeated),
  // A number that is far from its line is always asked. One that is only a little off is asked when others repeat it.
  wrong: () => {
    const far = each((s) => ({ say: s.angle === undefined ? String(Math.round(valueOf(s) * 1.3 + 1)) : "125°" }), "far off", told);
    const near = each((s, i) => (NEEDED.includes(i) || s.angle !== undefined ? undefined : { say: (valueOf(s) + 0.1).toFixed(2).replace(/0$/, "") }), "a little off", (asked, i, what) => assert.ok(asked.length >= 1 && ["sum", "loose"].includes(asked[0]), `${what}: ${asked}`));
    return `${far}; a little off: ${near}`;
  },
  // Two sizes less, where only one is too many: it asks, and says nothing about the part before that.
  few: () => {
    let n = 0;
    for (let a = 0; a < 9; a += 1) for (let b = a + 1; b < 9; b += 1) {
      const part = other(ONE_OVER, (s, i) => (i === a || i === b ? null : s));
      const what = `without sizes ${a + 1} and ${b + 1}`;
      const { asked, flat } = run(part, what);
      const first = settle(begin(flat));
      assert.ok(!first.done && first.corners === null && first.missing >= 1 && first.question, what);
      assert.ok(asked.length >= first.missing && asked.every((q) => q === "missing"), `${what}: ${asked}`);
      n += 1;
    }
    return `${n} drawings, each one asked about`;
  },
  // The file: each size with its ends on the edges that it measures.
  file: async () => {
    const work = fileFor(run(PLATE, "the file"));
    const { drawing, dimensions } = work;
    assert.deepEqual(dimensions.map((d) => `${d.name} ${d.text}`).sort(), ["corner angle 135°", "height between corners 9", "lower edge 44", "right edge 14", "right edge 20", "slope 33.94", "thickness 10", "total height 58", "total width 80", "upper edge 36", "width between corners 12"]);
    assert.ok(dimensions.every((d) => d.confirmed && !d.doubtful));
    assert.deepEqual([drawing.unit, drawing.lines.length, drawing.lines[0].lines.length, drawing.scale.distance], ["mm", 1, 8, 80]);
    const xs = new Set(drawing.lines[0].lines.flatMap(([x, , u]) => [x, u]));
    const level = dimensions.filter((d) => d.kind === "length" && d.points.length && d.points[0][1] === d.points[1][1]);
    for (const d of level) for (const [x] of d.points) assert.ok(xs.has(x), `${d.name}: ${x}`);
    // The plugin's tests build the part from this very file.
    if (process.argv.includes("--write")) await writeFile(EXAMPLE, short(write(work)));
    assert.equal(await readFile(EXAMPLE, "utf8"), short(write(work)), "the example is not what the page saves now: run this with --write");
    // A number that could not be read is a note there, and no size.
    const blurred = fileFor(run(but(PLATE, 1, { hide: "smear" }), "the file without a number"));
    assert.equal(blurred.dimensions.find((d) => d.kind === "note").text, "This number could not be read. From the other sizes it is 80 = 12 + 44 + 33.94 x cos 45°");
    assert.ok(!blurred.dimensions.some((d) => d.value === 80));
    return "2 files of the format";
  },
  // What this reader is not made for is left to the other one, and nothing breaks it.
  others: () => {
    const { pic } = paint(PLATE);
    const with_ = (draw) => {
      const g = pic.g.slice();
      draw(g, pic);
      return { ...pic, g };
    };
    const ring = (cx, cy, r) => (g, { w }) => {
      for (let a = 0; a < 3000; a += 1) for (let d = -2; d <= 2; d += 0.5) g[Math.round(cy + (r + d) * Math.sin(a)) * w + Math.round(cx + (r + d) * Math.cos(a))] = 10;
    };
    let seed = 7;
    const chance = () => (seed = (seed * 48271) % 2147483647) / 2147483647;
    const cases = {
      "a hole": with_(ring(350, 420, 60)),
      "a gap in the outline": with_((g, { w }) => { for (let y = 300; y < 360; y += 1) for (let x = 180; x < 200; x += 1) g[y * w + x] = 255; }),
      "white": { w: 300, h: 200, g: new Uint8Array(60000).fill(255) },
      "black": { w: 300, h: 200, g: new Uint8Array(60000) },
      "one pixel": { w: 1, h: 1, g: new Uint8Array(1) },
      "noise": { w: 500, h: 400, g: Uint8Array.from({ length: 200000 }, () => 255 * chance()) },
      "no numbers": paint(other(PLATE, (s) => ({ ...s, hide: "number" }))).pic,
      "no sizes": paint({ ...PLATE, sizes: [] }).pic,
    };
    for (const [name, picture] of Object.entries(cases)) {
      const got = readFlat(picture, recognize);
      if (say) console.log(name, got.state, got.why);
      assert.equal(got.state, "none", name);
    }
    return `${Object.keys(cases).length} pictures left to the other reader`;
  },
};

const { asked } = run(PLATE, "as it is");
assert.deepEqual(asked, []);
for (const [name, group] of Object.entries(groups)) if (!only || only === name) console.log(`flat, ${name}: ${await group()}: ok`);
process.exit(0);
