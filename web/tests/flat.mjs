// A flat outline from a picture to its true corners and holes (#31), on drawings that are painted here. Each size in turn is
// taken away, blurred, or stands wrong: the same part has to come out, or a question. A value that is wrong and that nobody
// asked about is the worst fault, so it is looked for each time. Original code.
// Run: node web/tests/flat.mjs <built page> [gone|bare|blurred|wrong|few|holes|proof|file|back|others] [--say] [--write]
// --write: puts the files of the two plates into format/examples, for the tests of the plugin.

import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { problems, read as readWork, write } from "../../format/check.js";
import { keeps } from "../page/flat-ask.js";
import { fileOf } from "../page/flat-file.js";
import { readFlat } from "../page/flat.js";
import { isThrough, nextOf, otherWords } from "../page/flat-next.js";
import { saidOf } from "../page/flat-said.js";
import { agree, answer, begin, inOneLine, leaveOut, settle } from "../page/flat-state.js";
import { typedSize, typedThickness } from "../page/flat-typed.js";
import { area, HOLES, paint, PLATE } from "./flat-paint.mjs";
import { person } from "./flat-person.mjs";
import { readScan, recognizer } from "./scan-hands.mjs";

const [dir = "target/web-page", only] = process.argv.slice(2).filter((a) => !a.startsWith("--"));
const schema = async (n) => JSON.parse(await readFile(new URL(`../../format/pdf2sc-${n}.schema.json`, import.meta.url), "utf8"));
const schemas = { 1: await schema(1), 2: await schema(2) };
globalThis.document = { getElementById: () => null };
const built = (name) => import(pathToFileURL(resolve(dir, name)).href);
const [{ newWork }, { takeOver }] = [await built("work.js"), await built("flat-by-hand.js")];
const say = process.argv.includes("--say");
// The examples with each point in one line: files here stay under 400 lines.
const short = (text) => text.replace(/\[\s+([-\d.]+),\s+([-\d.]+)\s+\]/g, "[$1, $2]");
const recognize = await recognizer();
// As the picture has it: y down, from the upper left corner of the part.
function truthOf({ corners, holes = [] }) {
  const top = Math.max(...corners.map(([, y]) => y));
  const left = Math.min(...corners.map(([x]) => x));
  const down = ([x, y]) => [x - left, top - y];
  const all = holes.map(({ at, d }) => ({ centre: down(at), radius: d / 2, equal: holes.filter((h) => h.d === d).length }));
  return { corners: corners.map(down), holes: all.sort((p, q) => p.centre[1] - q.centre[1] || p.centre[0] - q.centre[0]) };
}
// The part with other sizes: `by(size, i)` gives what is there instead, or null for nothing.
const other = (part, by) => ({ ...part, sizes: part.sizes.map(by).filter(Boolean) });
const but = (part, i, change) => other(part, (s, k) => (k === i ? change && { ...s, ...change } : s));
// Without the angle there is exactly one size too many.
const ONE_OVER = but(PLATE, 9, null);
const PARTS = [["two over", PLATE], ["one over", ONE_OVER]];
const NEEDED = [0, 5]; // nothing repeats these two sizes

// As the page does it, when the person has said that the picture stands upright.
function flatOf(pic) {
  let seen = null;
  const result = readScan(pic, { width: pic.w, height: pic.h, unit: "px" }, recognize, 0, (found) => { seen = found; });
  return seen ? readFlat(result, seen) : { state: "none", why: result.state };
}
const read = (part) => {
  const { pic } = paint(part);
  const flat = flatOf(pic);
  assert.equal(flat.state, "outline", `declined: ${flat.why}`);
  return { ...flat, page: { width: pic.w, height: pic.h, unit: "px" } };
};

// Reads it, plays the person, and compares each corner and hole with the true part. Gives the questions.
function run(part, what) {
  const flat = read(part);
  const truth = truthOf(part);
  assert.equal(flat.holes.length, truth.holes.length, `${what}: holes`);
  const { asked, looks, wrong, now, state } = person(flat, truth);
  if (say) console.log(what, "|", asked.join() || "-", "|", looks, "looks |", now.list.filter((r) => r.how !== "right").map((r) => `${r.id} ${r.how} ${r.text}${r.reason ? ` = ${r.reason}` : ""}`).join("; "));
  assert.deepEqual(wrong, [], `${what}: ${asked}`);
  assert.ok(now.done, `${what}: not done`);
  const is = now.corners.map((c) => c.map((s) => s.value));
  // A slope of 24 by 24 stands there as 33.94.
  [...truth.corners, ...truth.holes.map((h) => h.centre)].forEach((want, i) => want.forEach((v, k) => assert.ok(Math.abs(v - is[i][k]) < 0.02, `${what}: place ${i} is at ${is[i]}, not ${want}`)));
  assert.ok(Math.abs(area(is.slice(0, part.corners.length)) - area(part.corners)) < 2, `${what}: area`);
  return { asked, looks, flat, state, now };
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

async function example(name, work) {
  const at = new URL(`../../format/examples/${name}.pdf2sc.json`, import.meta.url);
  if (process.argv.includes("--write")) await writeFile(at, short(write(work)));
  assert.equal(await readFile(at, "utf8"), short(write(work)), `the example ${name} is not what the page saves now: run this with --write`);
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
  return `${all} drawings, ${quiet} with nothing to do but to look at each size`;
};
// What others repeat is worked out; what nothing repeats is asked, once.
const repeated = (asked, i, what) => {
  const left = asked.filter((q) => q !== "loose"); // what nobody can read is shown too
  assert.deepEqual(left, NEEDED.includes(i) ? ["missing"] : [], what);
};
const told = (asked, i, what) => assert.ok(asked.length >= 1, `${what}: ${asked}`);
const valueOf = ({ x, y, long, angle }) => {
  const c = PLATE.corners;
  if (angle !== undefined) return 135;
  const [p, q] = (x ?? y ?? long).map((i) => c[i]);
  return x ? Math.abs(p[0] - q[0]) : y ? Math.abs(p[1] - q[1]) : Math.hypot(p[0] - q[0], p[1] - q[1]);
};
const hole = (i, by) => ({ ...HOLES, holes: HOLES.holes.map((h, k) => (k === i ? { ...h, ...by } : h)) });

const groups = {
  gone: () => each(null, "gone", repeated),
  bare: () => each({ hide: "number" }, "without its number", repeated),
  blurred: () => each({ hide: "smear" }, "blurred", repeated),
  // A number that is far from its line is always asked. One that is only a little off is asked when others repeat it.
  wrong: () => {
    const far = each((s) => ({ say: s.angle === undefined ? String(Math.round(valueOf(s) * 1.3 + 1)) : "125°" }), "far off", told);
    const near = each((s, i) => (NEEDED.includes(i) || s.angle !== undefined ? undefined : { say: (valueOf(s) + 0.1).toFixed(2).replace(/0$/, "") }), "a little off", told);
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
      assert.ok(!first.done && first.corners === null && first.missing >= 1, what);
      assert.ok(asked.length >= first.missing && asked.every((q) => q === "missing"), `${what}: ${asked}`);
      n += 1;
    }
    return `${n} drawings, each one asked about`;
  },
  // Holes: how many, how large, where, in line, and whether they go through.
  holes: () => {
    const cases = [
      ["as it is", HOLES, ["row"]],
      ["without THRU", hole(0, { say: "4x Ø9" }), ["row", "through"]],
      ["typical", hole(0, { say: "Ø9 TYP THRU" }), ["row"]],
      ["a count that is lost", hole(0, { say: "Ø9 THRU" }), ["bare", "row"]],
      ["another count", hole(0, { say: "3x Ø9 THRU" }), ["bare", "row"]],
      ["a hole without a size", hole(4, { say: null }), ["bare", "row", "through"]],
      ["a hole without a place", but(HOLES, 6, null), ["row", "missing"]],
      ["a row without a place", but(but(HOLES, 1, null), 0, null), ["row", "missing", "missing"]],
      ["a size without its hole", hole(4, { say: "Ø26 THRU" }), ["line"]],
    ];
    // A hole as small as a letter, or smaller, is seen too.
    for (const d of [5, 4, 3, 2.5, 2, 1.5, 1, 0.6]) {
      const flat = flatOf(paint({ ...HOLES, holes: [...HOLES.holes, { at: [62, 14], d }] }).pic);
      assert.ok(flat.holes.length === 6 || (d < 1.5 && flat.lines.length), `a hole of ${d} mm is not seen`);
    }
    for (const [what, part, want] of cases) {
      const { asked } = run(part, `holes, ${what}`);
      for (const q of want) assert.ok(asked.includes(q), `${what}: ${asked}, not ${want}`);
      if (what === "as it is") assert.deepEqual(asked, want);
    }
    return `${cases.length} plates with holes`;
  },
  // What the outline does not prove is a question or no part.
  proof: () => {
    const first = (part) => {
      const flat = flatOf(paint(part).pic);
      if (flat.state !== "outline") return flat.why;
      const { asked, wrong } = person(flat, truthOf(part));
      return [...asked, ...wrong].join();
    };
    const step = { ...HOLES, thin: [[[0, 38], [90, 38]]] };
    const pocket = { ...HOLES, thin: [[[55, 5], [68, 5]], [[68, 5], [68, 15]], [[68, 15], [55, 15]], [[55, 15], [55, 5]]] };
    const text = { ...HOLES, extra: [{ text: "THREE", at: [45, 8] }] };
    const cases = {
      "a step across the part": [first(step), /stops at "lines"/],
      "a bend through the middle of a hole": [first({ ...HOLES, thin: [[[0, 30], [90, 30]]] }), /stops at "lines"/],
      "a pocket": [first(pocket), /stops at "lines"/],
      "a thread, a thin circle around a hole": [first({ ...HOLES, rings: [{ at: [45, 30], d: 24, thin: true }] }), /stops at "lines"/],
      "a counterbore": [first({ ...HOLES, rings: [{ at: [45, 30], d: 26 }] }), /^rings$/],
      "a second view": [first({ ...HOLES, thick: [[[98, 60], [104, 60]], [[104, 60], [104, 0]], [[104, 0], [98, 0]], [[98, 0], [98, 60]]] }), /^more$/],
      "a circle with a gap": [first(hole(4, { from: 20, till: 340 })), /^round$/],
      "an arc that is an edge": [first({ ...HOLES, rings: [], holes: [...HOLES.holes, { at: [60, 12], d: 14, from: 0, till: 180 }] }), /^round$/],
      "words that are no size": [first(text), /loose/],
    };
    for (const [what, [is, want]] of Object.entries(cases)) assert.match(is, want, what);
    // A tolerance that is not typed stays with the size, and ±0 takes it away.
    assert.deepEqual(typedSize("36 ±0", "length", "mm"), { value: 36, text: "36", tolerance: null });
    const limited = begin(flatOf(paint(but(PLATE, 0, { say: "36±0.1" })).pic));
    const wide = settle(limited).list.find((r) => r.text === "36");
    assert.deepEqual(wide.size.tolerance, { upper: 0.1, lower: -0.1 });
    assert.match(keeps(wide), /^Its tolerance ±0\.1 stays/);
    const typedAs = (text) => { const { value, text: number, ...more } = typedSize(text, "length", "mm"); return answer(limited, wide, value, number, more).sizes.find((s) => s.id === wide.id); };
    assert.deepEqual(["37", "37 ±0.2", "37 ±0"].map((t) => typedAs(t).tolerance), [{ upper: 0.1, lower: -0.1 }, { upper: 0.2, lower: -0.2 }, null]);
    assert.deepEqual(typedSize("4x Ø9 +0.1 0", "diameter", "mm"), { value: 9, text: "Ø9", tolerance: { upper: 0.1, lower: 0 }, count: 4 });
    assert.deepEqual(typedSize("3-7/16", "length", "inch"), { value: 3.4375, text: "3-7/16" });
    assert.deepEqual(typedSize("36 ±0.1", "length", "mm"), { value: 36, text: "36", tolerance: { upper: 0.1, lower: -0.1 } });
    assert.ok(typedSize("2x 12", "length", "mm").error && typedSize("", "length", "mm").error && typedSize("36 +0.1", "length", "mm").error);
    // The messages name only what this list has, and what would be shown as 0 is not taken.
    for (const [typed, kind] of [["10 inch", "length"], ["999x 9", "length"], [".630/.620", "length"], ["0.0000001", "length"], ["0.00001", "diameter"]]) {
      for (const { error } of [typedSize(typed, kind, "mm"), typedThickness(typed, "mm")]) assert.ok(error && !/step 1|How many times|under "Tolerance"/.test(error), `${typed}: ${error}`);
    }
    assert.match(typedThickness("10 ±0.1", "mm").error, /no tolerance here/);
    assert.deepEqual(typedThickness("10", "mm"), { value: 10 });
    // The words beside a hole: what the plugin refuses is asked here.
    for (const words of ["THRU", "thru.", "THRU ALL", "THRU HOLES", "H7", "H7, THRU", "TYP. THRU", "THRU REF", null]) assert.equal(otherWords({ words, kind: "diameter" }), "", words);
    for (const words of ["M6", "M10", "M6x1", "C2", "h7", "H19", "H7 H8", "R5", "CBORE", "HEX", "HOLE"]) assert.equal(otherWords({ words: `${words} THRU`, kind: "diameter" }), words, words);
    assert.equal(otherWords({ words: "H7 THRU", kind: "radius" }), "H7");
    assert.deepEqual(["THRU", "Through ALL", "THRUST", null].map((words) => isThrough({ words })), [true, true, false, false]);
    return `${Object.keys(cases).length} pictures, each asked about or refused`;
  },
  // The file: each size with its ends on the edges and holes that it measures.
  file: async () => {
    const work = fileFor(run(PLATE, "the file"));
    const { drawing, dimensions } = work;
    assert.deepEqual(dimensions.map((d) => `${d.name} ${d.text}`).sort(), ["corner angle 135°", "height between corners 9", "lower edge 44", "right edge 14", "right edge 20", "slope 33.94", "thickness 10", "total height 58", "total width 80", "upper edge 36", "width between corners 12"]);
    assert.ok(dimensions.every((d) => d.confirmed && !d.doubtful));
    assert.deepEqual([drawing.unit, drawing.lines.length, drawing.lines[0].lines.length, drawing.scale.distance], ["mm", 1, 8, 80]);
    const xs = new Set(drawing.lines[0].lines.flatMap(([x, , u]) => [x, u]));
    const level = dimensions.filter((d) => d.kind === "length" && d.points.length && d.points[0][1] === d.points[1][1]);
    for (const d of level) for (const [x] of d.points) assert.ok(xs.has(x), `${d.name}: ${x}`);
    // The plugin's tests build the parts from these very files.
    await example("flat-plate", work);
    const holes = fileFor(run(HOLES, "the file with holes"));
    assert.deepEqual(holes.dimensions.filter((d) => d.kind === "diameter").map((d) => [d.text, d.count, d.words, d.corrected_from]).sort(), [["Ø20", 1, "THRU", null], ["Ø9", 4, "THRU", null]]);
    assert.equal(holes.drawing.lines[0].arcs.length, 5);
    await example("flat-holes", holes);
    // A number that could not be read is a note there, and no size.
    const blurred = fileFor(run(but(PLATE, 1, { hide: "smear" }), "the file without a number"));
    assert.equal(blurred.dimensions.find((d) => d.kind === "note").text, "This number could not be read. From the other sizes it is 80 = 12 + 44 + 33.94 x cos 45°");
    assert.ok(!blurred.dimensions.some((d) => d.value === 80));
    // What the person takes away stands in the file as a note, and each answer can be taken back.
    const { flat, state, now } = run(PLATE, "the file without a size");
    const row = now.list.find((r) => r.text === "58");
    const without = leaveOut(state, row);
    const file = fileFor({ flat, state: without, now: settle(without) });
    assert.equal(file.dimensions.find((d) => d.kind === "note").text, '"58" is no size of this part, as the person said.');
    assert.ok(!file.dimensions.some((d) => d.value === 58));
    const [{ text, undo }] = saidOf(without);
    assert.equal(text, '"58" is no size of this part');
    const back = undo(without);
    assert.deepEqual([saidOf(back), back.sizes.map((s) => s.id), nextOf(back, settle(back)).row.id], [[], state.sizes.map((s) => s.id), row.id], "it is back in its place, and asked again");
    const two = inOneLine(inOneLine(state, [{ axis: "x", a: 0, b: 1 }], true), [{ axis: "y", a: 0, b: 1 }, { axis: "y", a: 1, b: 2 }], false);
    const one = saidOf(two)[0].undo(two);
    assert.deepEqual(one.sames.map((s) => s.axis), ["y", "y"], "the pairs of one answer go together");
    assert.equal(new Set(inOneLine(one, [{ axis: "x", a: 0, b: 1 }], true).sames.map((s) => s.id)).size, 3);
    assert.equal(agree(back, row).out.length, 0);
    return "4 files of the format";
  },
  // Back from the steps by hand: what was said there is in the list, or it is named.
  back: () => {
    const { state } = run(PLATE, "back from the steps by hand");
    const corners = ([a, b, c, d]) => [[a, b], [c, b], [c, d], [a, d]];
    const hand = state.sizes.map((s, i) => ({ id: `d${i + 1}`, kind: s.kind, about: null, name: null, words: null, belongs_to: null, text: s.readings[0].text, value: s.readings[0].value, unit: s.kind === "angle" ? "degree" : "mm", tolerance: null, count: 1, points: [], view: null, read_by: { who: "reader", name: "test" }, doubtful: false, corrected_from: null, confirmed: false }));
    const places = new Map(hand.map(({ id }, i) => [id, corners(state.sizes[i].box)]));
    const nine = hand.findIndex((d) => d.text === "9");
    const by = (change, i = nine) => hand.map((d, k) => (k === i ? { ...d, ...change } : d));
    const back = (now, from = state) => takeOver(from, hand, now, places, places);
    const inList = (s) => s.sizes[nine];
    const fresh = begin(first.flat);
    const eight = { text: "8", value: 8, confirmed: true, corrected_from: { text: "9", value: 9 } };
    assert.deepEqual(back(hand), { state, taken: [], again: [], left: [] }, "without a change nothing is said");
    for (const from of [state, fresh]) {
      const { state: now, taken, left } = back(by(eight), from);
      assert.deepEqual([inList(now).value, inList(now).person, inList(now).first.text, taken, left], [8, true, "9", ["Length 9, now 8"], []], "a correction wins, also over a size that was looked at");
    }
    assert.deepEqual([inList(back(by({ tolerance: { upper: 0.1, lower: -0.1 }, confirmed: true }), fresh).state).tolerance], [{ upper: 0.1, lower: -0.1 }]);
    const looked = back(by({ confirmed: true }), fresh);
    assert.deepEqual([inList(looked.state).person, inList(looked.state).changed, looked.taken], [true, false, ["Length 9"]]);
    // Corrected in the list, and then the old number confirmed by hand: two answers, so it is asked again.
    const two = back(by({ confirmed: true }), answer(fresh, { id: inList(fresh).id, size: inList(fresh) }, 8, "8"));
    assert.deepEqual([inList(two.state).person, two.again, two.taken], [false, ["Length 9"], []]);
    // Both have changed something of one size: each keeps what is its own, and only a number that both have is asked again (#150).
    const inTheList = (value, more) => answer(fresh, { id: inList(fresh).id, size: inList(fresh) }, value, String(value), more);
    const [wide, close] = [0.2, 0.1].map((v) => ({ upper: v, lower: -v }));
    const both = (now, from) => {
      const { state: next, taken, again, left } = back(by({ confirmed: true, ...now }), from);
      const { person, value, tolerance, count } = inList(next);
      return [person ? value : "asked", tolerance, count, ...taken, ...again.map((words) => `again: ${words}`), ...left];
    };
    assert.deepEqual(both({ tolerance: close }, inTheList(8)), ["asked", close, 1, "again: Length 9, now 9 ±0.1"], "the 8 of the list is not taken back in silence");
    assert.deepEqual(both({ count: 2 }, inTheList(8)), ["asked", null, 2, "again: Length 9, now 2 x 9"]);
    assert.deepEqual(both({ text: "7", value: 7 }, inTheList(9, { tolerance: wide })), [7, wide, 1, "Length 9, now 7 ±0.2"], "the tolerance of the list stays");
    assert.deepEqual(both({ text: "7", value: 7 }, inTheList(9, { count: 2 })), [7, null, 2, "Length 9, now 2 x 7"]);
    assert.deepEqual(both({ count: 2 }, inTheList(9, { tolerance: wide })), [9, wide, 2, "Length 9, now 2 x 9 ±0.2"]);
    assert.deepEqual(both({ count: 2 }, inTheList(8, { tolerance: wide })), ["asked", wide, 2, "again: Length 9, now 2 x 9 ±0.2"], "asked again with all that both have said");
    assert.deepEqual(both({ tolerance: close }, inTheList(8, { count: 2 })), ["asked", close, 2, "again: Length 9, now 2 x 9 ±0.1"]);
    assert.deepEqual(both({ text: "7", value: 7, tolerance: close }, inTheList(8, { tolerance: wide })), [7, close, 1, "Length 9, now 7 ±0.1"], "what is newer wins");
    assert.deepEqual(both({ text: "8", value: 8 }, inTheList(8, { tolerance: wide })), [8, wide, 1], "both say the same, so nothing is told");
    // Turned and turned back, the drawing is read again and its sizes get other ids: the place says which one is which.
    const newId = (id) => `d${(Number(id.slice(1)) % hand.length) + 1}`;
    const again = new Map([...places].map(([id, place]) => [newId(id), place]));
    const other = (list) => list.map((d) => ({ ...d, id: newId(d.id) }));
    assert.deepEqual(takeOver(state, hand, other(hand), places, again), { state, taken: [], again: [], left: [] }, "the same sizes with other ids");
    const turned = takeOver(state, hand, other(by(eight)), places, again);
    assert.deepEqual([inList(turned.state).value, turned.taken, turned.left], [8, ["Length 9, now 8"], []]);
    // The proposals are taken away: what was corrected before still goes over. A new mark with an old id is another size.
    const mark = { ...hand[0], text: "5", value: 5, read_by: { who: "person", name: null }, confirmed: true };
    const away = takeOver(state, hand, [by(eight)[nine], mark], places, places);
    assert.deepEqual([inList(away.state).value, away.taken, away.left[0], away.left.length], [8, ["Length 9, now 8"], "added: Angle 5", hand.length]);
    assert.equal(away.state.sizes[0], state.sizes[0]);
    // Read again, and then the proposals are taken away: an id of the new reading that another size had before says nothing.
    const next = hand.find((d, i) => i !== nine && d.kind === "length" && state.sizes[i].kind === "length");
    const moved = { ...by(eight)[nine], id: next.id };
    const later = takeOver(state, hand, [moved], places, new Map([[next.id, places.get(hand[nine].id)]]));
    assert.deepEqual([later.taken, inList(later.state).value, later.left.length], [["Length 9, now 8"], 8, hand.length - 1]);
    const lost = takeOver(state, hand, [moved], places, new Map());
    assert.deepEqual([lost.state, lost.taken, lost.left[0], lost.left.length], [state, [], "added: Length 8", hand.length + 1], "without a place it is named, not guessed");
    // A new mark can get the id of the last size when that one is deleted.
    const [last, instead] = [hand.at(-1), { ...mark, id: hand.at(-1).id }];
    const deleted = takeOver(state, hand, [...hand.slice(0, -1), instead], places, places);
    assert.deepEqual([deleted.state, deleted.taken, deleted.left.map((words) => words.split(":")[0])], [state, [], ["added", "deleted"]], last.id);
    // A mark of the person that has the id of a size that was read, then and now: the change is that of the mark, not of the size.
    const own = { ...mark, id: hand[nine].id, kind: "length", text: "12", value: 12 };
    const mine = takeOver(fresh, [own], [{ ...own, text: "10", value: 10 }], places, places);
    assert.deepEqual([mine.state, mine.taken, mine.again, mine.left], [fresh, [], [], ["Length 12, now 10"]]);
    const extra = { ...hand[nine], id: "d99", text: "5", value: 5, confirmed: true };
    for (const [now, want] of [
      [[...hand, extra], ["added: Length 5"]],
      [hand.filter((_, i) => i !== nine), ["deleted: Length 9"]],
      [by({ words: "TYP", confirmed: true }), ["Length 9, now 9 (TYP)"]],
      [by({ text: null, value: null, confirmed: true }), ["Length 9, now no value"]],
      [by({ ...eight, points: [[1, 1], [2, 2]] }), ["Length 9, now 8"]],
      [by({ doubtful: true, confirmed: true }), ["Length 9, which you are not sure of"]],
      [by({ points: [[1, 1], [2, 2]], confirmed: true }), ["Length 9, with its mark in another place"]],
    ]) {
      const got = back(now);
      assert.deepEqual([got.left, got.taken], [want, []]);
      assert.equal(got.state, state, "the list is as it was");
    }
    return "30 ways back";
  },
  // What this reader is not made for is left to the list by hand, and nothing breaks it.
  others: () => {
    const { pic } = paint(PLATE);
    const with_ = (draw) => {
      const g = pic.g.slice();
      draw(g, pic);
      return { ...pic, g };
    };
    let seed = 7;
    const chance = () => (seed = (seed * 48271) % 2147483647) / 2147483647;
    const cases = {
      "a gap in the outline": with_((g, { w }) => { for (let y = 300; y < 360; y += 1) for (let x = 180; x < 200; x += 1) g[y * w + x] = 255; }),
      "white": { w: 300, h: 200, g: new Uint8Array(60000).fill(255) },
      "black": { w: 300, h: 200, g: new Uint8Array(60000) },
      "one pixel": { w: 1, h: 1, g: new Uint8Array(1) },
      "noise": { w: 500, h: 400, g: Uint8Array.from({ length: 200000 }, () => 255 * chance()) },
      "no numbers": paint(other(PLATE, (s) => ({ ...s, hide: "number" }))).pic,
      "no sizes": paint({ ...PLATE, sizes: [] }).pic,
    };
    for (const [name, picture] of Object.entries(cases)) {
      const got = flatOf(picture);
      if (say) console.log(name, got.state, got.why);
      assert.equal(got.state, "none", name);
    }
    return `${Object.keys(cases).length} pictures left to the list by hand`;
  },
};

const first = run(PLATE, "as it is");
assert.deepEqual([first.asked, first.looks], [[], 10], "each size has its own look, and nothing else is asked");
assert.equal(nextOf(begin(first.flat), settle(begin(first.flat))).type, "each");
for (const [name, group] of Object.entries(groups)) if (!only || only === name) console.log(`flat, ${name}: ${await group()}: ok`);
process.exit(0);
