// Words that make a number a diameter or a thread: DRILL, REAM, BORE, TAP, and threads without the letters of their
// standard, such as 6-32, M5 and 7BA. Each stays with its words, and is asked about where it can mean something else. The
// small pages are made here, in points, y down. Original code.
// Usage: node web/tests/holes.mjs <built page>

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const { readPage } = await import(pathToFileURL(resolve(process.argv[2], "read.js")).href);
const EM = 10;
const text = (t, x, y, height = EM) => ({ text: t, at: [x, y], along: [1, 0], width: 0.52 * height * t.length, height });
const head = ([x, y], u) => [[x, y], [x - 8 * u, y + 1.4], [x - 8 * u, y - 1.4]];
const both = (...parts) => Object.fromEntries(["lines", "arcs", "fills", "texts"].map((k) => [k, parts.flatMap((p) => p[k] ?? [])]));
const page = (...parts) => readPage({ pictures: 0, unseen: 0, comments: [], ...both(...parts) }, { width: 700, height: 400 });
const level = (t, x0, x1, y) => ({
  lines: [[[x0, 20], [x0, y + 5]], [[x1, 20], [x1, y + 5]], [[x0 + 8, y], [x1 - 8, y]]], fills: [head([x0, y], -1), head([x1, y], 1)],
  texts: [text(t, (x0 + x1) / 2 - 2.6 * t.length, y - 4)],
});
// A sheet in inches at full size with two lengths, and a hole of half an inch with a leader to the texts `rows`.
const SHEET = both({ texts: [text("DIMENSIONS IN INCHES", 40, 392)] }, level("4", 40, 328, 350), level("2", 400, 544, 350));
const hole = (rows, sheet = SHEET) => page(sheet, {
  arcs: [{ centre: [150, 150], radius: 18, from: 0, sweep: 2 * Math.PI, ends: [[168, 150], [168, 150]], dash: false }],
  lines: [[[168, 150], [230, 150]]], fills: [head([168, 150], -1)], texts: rows.map((t, i) => text(t, 233, 153.5 + 12 * i)),
});
const found = (got) => got.sizes.filter((s) => s.at[1] < 300);
const says = (got) => found(got).map((s) => [s.kind, s.kind === "note" ? s.about : s.value, s.count, s.look]);
const named = (got, t) => got.sizes.some((s) => `${s.text} ${s.words}`.includes(t) || s.hints.some((h) => h.includes(t))) || got.others.some((o) => o.text.includes(t));

// The number at such a word is the diameter of the hole. The word stands in the name of the size, and a person looks.
for (const t of [".500 DRILL", "DRILL .500", "Drilled .500 thru", ".500 REAM", 'Reamed .500 thru', "BORE .500", ".500 BORED", "DRILL AND REAM .500", "1/2 DRILL", "DRILL 1/2 THRU", "DRILL: .500", ".500 ±.001 REAM"]) {
  const got = hole([t]);
  assert.deepEqual(says(got), [["diameter", 0.5, 1, true]], t);
  const [s] = found(got);
  assert.ok(s.points.length === 3 && s.fits === true && s.sure >= 0.5 && s.text.startsWith("Ø"), `${t}: at its hole`);
  assert.match(s.words, /drill|ream|bore/i, t);
  assert.ok(s.hints.some((h) => /diameter/.test(h)), t);
}
for (const [t, n] of [["2X .500 DRILL", 2], ["DRILL 4 HOLES .500", 4], [".500 DRILL 3 PLACES", 3], [".500 DRILL, 6 HOLES", 6]]) assert.deepEqual(says(hole([t])), [["diameter", 0.5, n, true]], t);
assert.deepEqual(says(hole([".500 DRILL .75 DEEP"])).sort(), [["diameter", 0.5, 1, true], ["note", "depth", 1, false]], "a drilled hole with its depth");
// Without a line the word tells it all the same.
assert.deepEqual(says(page(SHEET, { texts: [text("DRILL .250", 100, 200)] })), [["diameter", 0.25, 1, true]], "a drill without a line");

// What the page cannot read at a hole has no number, and is shown as it stands there: never as Ønull (#206).
for (const t of ["Ø12 C'BORE X 15 DEEP", "M12 X 1.75 X 20 DEEP"]) {
  const [s] = found(hole([t]));
  assert.deepEqual([s.kind, s.text, s.value, s.words, s.look], ["diameter", null, null, t, true], t);
  assert.ok(!JSON.stringify(s).includes("null\""), `${t}: ${JSON.stringify(s)}`);
}

// The same words in a row of their own above the number, or beside it.
for (const rows of [["Reamed", ".500 THRU"], ["DRILL", ".500"], ["DRILL & REAM", ".500 ±.001"]]) {
  const got = hole(rows);
  assert.deepEqual(says(got), [["diameter", 0.5, 1, true]], rows.join(" / "));
  assert.ok(found(got)[0].points.length === 3 && named(got, rows[0]), rows.join(" / "));
}
assert.deepEqual(says(page(SHEET, { texts: [text("DRILL", 100, 200), text(".250", 137, 200)] })), [["diameter", 0.25, 1, true]], "a word a little before its number");
// A dimension line goes between them, or they stand far apart, or another size is as near: no word is given away.
{
  const under = page(SHEET, level("1.5", 100, 208, 200), { texts: [text("REAM", 144, 183.5)], lines: [[[108, 186], [200, 186]], [[100, 180], [100, 190]], [[208, 180], [208, 190]]], fills: [head([100, 186], -1), head([208, 186], 1)] });
  assert.equal(found(under).find((s) => s.value === 1.5).kind, "length", "a dimension line between them");
  const far = page(SHEET, { texts: [text("REAM", 100, 200), text(".250", 100, 224)] });
  assert.equal(found(far).find((s) => s.value === 0.25).kind, "length", "two rows apart");
  const two = page(SHEET, { texts: [text("REAM", 100, 200), text(".250", 100, 212), text(".375", 130, 200)] });
  assert.ok(found(two).every((s) => s.kind === "length" && s.look), "two numbers as near");
  for (const got of [under, far, two]) assert.ok(named(got, "REAM"), "the word is not lost");
}

// What is no diameter by such a word: a count, a rod, a depth, a radius, an angle.
for (const t of ["DRILL 4 HOLES", "DRILL ROD .500", ".500 DRILL ROD", "DRILL DEPTH .500", ".500 BORE DEPTH", "BORE .500 DEEP", "DRILL POINT 118°", "BORED R.500", "DRILL .421 REAM .500", ".500 DRILL BUSHING"]) {
  for (const s of found(page(SHEET, { texts: [text(t, 100, 200)] }))) assert.ok(s.kind !== "diameter" && (s.look || s.kind === "note"), `${t}: ${JSON.stringify([s.kind, s.text, s.look])}`);
  assert.ok(named(page(SHEET, { texts: [text(t, 100, 200)] }), t.match(/[\d.]+/)[0]), `${t} is not lost`);
}
// A whole number can be the number of a drill, or a count: it is asked, but not on a sheet in mm.
const whole = (unit) => found(hole(["DRILL 12"], both({ texts: [text(`DIMENSIONS IN ${unit}`, 40, 392)] }, level("4", 40, 328, 350), level("2", 400, 544, 350))))[0];
assert.ok(whole("INCHES").hints.some((h) => /number of a drill/.test(h)) && whole("INCHES").look);
assert.ok(!whole("MM").hints.some((h) => /number of a drill/.test(h)) && whole("MM").look);

// Threads. [text, count, does it ask for a look?]
const THREADS = [
  ["TAP 1/4-20", 1, false], ["TAP M6", 1, false], ["TAPPED M5 THRU", 1, false], ["DRILL AND TAP 1/4-20", 1, false], ["DRILL & TAP M8 x 1.25", 1, false], ["Tapped thru 8-36", 1, false], ["Threaded 5-44", 1, false],
  ["Tapped 3-48", 1, false], ["TAP 10-32 2X", 2, false], ["TAP 1/4-20 4 PLACES", 4, false], ["TAP #10-32", 1, false], ["7BA", 1, false], ["7 BA", 1, false], ["TAP 2BA", 1, false], ["4X 0BA", 4, false], ["2 B.A.", 1, false], ["M5", 1, false],
  // Without a word these can also be a range.
  ["6-32", 1, true], ["4-40", 1, true], ["10-24", 1, true], ["6-32 2X", 2, true], ["12-28-2B", 1, true],
];
for (const [t, n, look] of THREADS) assert.deepEqual(says(hole([t])), [["note", "thread", n, look]], t);
assert.ok(found(hole(["6-32"]))[0].hints.some((h) => h.includes("a range from 6 to 32")));
for (const t of ["6-33", "7-32", "4-41", "13-24", "6-32-15", "30BA", "TAP 1/4", "TAP .312", "TAP 12", "1.6-32", "BA", "2BAR"]) assert.ok(!says(hole([t])).some(([, about]) => about === "thread"), `${t} is no thread`);
// In two rows, and a fraction in small letters with its pitch behind it.
assert.deepEqual(says(hole(["Tapped", "thru 8-36"])), [["note", "thread", 1, false]], "a thread in two rows");
{
  const got = page(SHEET, { texts: [text("3/8", 100, 199, 7), text("-16", 111.1, 200)] });
  assert.deepEqual(says(got), [["note", "thread", 1, false]], "a small fraction and its pitch");
  assert.equal(found(got)[0].text, "3/8-16");
  const no = page(SHEET, { texts: [text("3/8", 100, 199, 7), text("-.005", 111.1, 200)] });
  assert.ok(!says(no).some(([, about]) => about === "thread"), "a small fraction and a tolerance");
}
// A hole that a screw goes through has no thread, and its size is not said.
for (const t of ["CLEARANCE 8-32", "Clearance hole for M6", "M6 CLEARANCE"]) {
  const [s] = found(hole([t]));
  assert.deepEqual([s.kind, s.about, s.look], ["note", "other", true], t);
  assert.ok(s.hints.some((h) => h.includes("its size is not said")), t);
}
// What stands before such a word and behind it does not become one number (#45).
for (const [t, one] of [["2 DRILL 3/8", 2.375], ["4 DRILL 1/2 THRU", 4.5], ["1 BORE 1/2", 1.5], ["2 DRILL AND REAM 3/8", 2.375], ["Ø3 DRILL 1/2", 3.5], ["2 DRILL 3/8 1.5 DEEP", 2.375], ["3 DRILL /8", 0.375]]) {
  const got = hole([t]);
  for (const s of found(got)) assert.ok(s.value !== one && (s.look || s.kind === "note"), `${t}: ${s.kind} ${s.value}`);
  assert.ok(named(got, t.match(/DRILL|BORE/)[0]), `${t} is not lost`);
  assert.ok(named(got, t.match(/\d?\/\d/)[0]), `${t}: its fraction is not lost`);
}
for (const [t, value, n] of [["DRILL 2 3/8", 2.375, 1], ["2 3/8 DRILL", 2.375, 1], ["2 HOLES DRILL 3/8", 0.375, 2], ["1/2 DRILL 3 PLACES", 0.5, 3], [".500 DRILL ±.001", 0.5, 1]]) assert.deepEqual(says(hole([t])), [["diameter", value, n, true]], t);
// The count of a hole for a screw, from before and behind the word (#45). One that is not clear is said.
for (const [t, n] of [["4X M6 CLEARANCE", 4], ["4 HOLES M6 CLEARANCE", 4], ["CLEARANCE FOR M6 4 PLACES", 4], ["M6 CLEARANCE 4X", 4], ["M6 CLEARANCE, 4 PLACES", 4], ["M6 CLEARANCE HOLES (4X)", 4], ["2X CLEARANCE FOR M6", 2], ["4 CLEARANCE HOLES FOR M6", 4], ["2X 8-32 CLEARANCE THRU", 2], ["M6 CLEARANCE", 1]]) {
  assert.deepEqual(says(hole([t])), [["note", "other", n, true]], t);
  assert.ok(found(hole([t]))[0].hints.every((h) => !/How many|range/.test(h)), t);
}
for (const t of ["2X M6 CLEARANCE 4 PLACES", "CLEARANCE FOR M6 TYP", "M6 CLEARANCE HOLES (4)"]) {
  const [s] = found(hole([t]));
  assert.ok(s.about === "other" && s.count === 1 && s.look && s.hints.some((h) => h.startsWith("How many times")), t);
}
assert.ok(!says(hole(["3 CLEARANCE 3/8-16 UNC"])).some(([, about]) => about === "other"), "a number before the word and the thread behind it are not put together");
// A drill, a reamer or a bore behind a thread is a size that is not read: a person looks (#45).
for (const t of ["7BA TAP DRILL 2.1", "TAPPED 10-32 UNF DRILL .159", "TAPPED 10-32 UNF DRILL .159 .50 DEEP", "TAPPED 1/4-20 UNC DRILL .201", "4X 1/4-20 UNC DRILL .201", "1/4-20 UNC-2B .201 DRILL", "5/16-18 UNC DRILL F", "1/4-20 UNC REAM .25", "1/4-20 UNC C'BORE .5", "2X 1/4-20 UNC COUNTERBORE .5", "1/4-20 UNC CSK .5"]) {
  const [s] = found(hole([t]));
  assert.deepEqual([s.about, s.look], ["thread", true], t);
  assert.ok(s.hints.some((h) => h.startsWith("A length, a depth or a drill")), t);
}
for (const t of ["DRILL AND TAP 1/4-20 UNC", "1/4-20 UNC DRILL AND TAP", "1/4-20 UNC DRILL & TAP 2X", "TAPPED 1/4-20 UNC-2B .50 DEEP"]) assert.equal(says(hole([t]))[0][3], false, `${t} has nothing to ask`);
// The word TAPPED over a pair that could be a range alone (#45); a word that is no tap changes nothing there.
for (const rows of [["TAPPED", "8-32 THRU"], ["Tapped", "8-32"], ["TAP", "10-32 2X"], ["DRILL AND TAP", "6-32 THRU"]]) {
  const got = hole(rows);
  assert.deepEqual(says(got), [["note", "thread", /2X/.test(rows[1]) ? 2 : 1, false]], rows.join(" / "));
  assert.equal(found(got)[0].text, rows.join(" "));
  assert.ok(!got.others.some((o) => o.text === rows[0]), "the word is in the thread, and not left over");
}
for (const rows of [["DRILL", "8-32 THRU"], ["TAPPED", "3/8-16 UNC 2X 4 PLACES"]]) assert.ok(says(hole(rows))[0][3] && named(hole(rows), rows[0]), rows.join(" / "));
assert.equal(says(hole(["7BA TAP DRILL 2.1"]))[0][3], true, "a drill behind a thread is asked about");
// The unit at the sizes (#30), on sheets without words for it: a drilled hole says its unit as every size does, also in two
// rows, and a thread in two pieces says none, so the unit is asked after the pieces are put together.
{
  const bare = both(level('4"', 40, 328, 350), level('2"', 400, 544, 350));
  for (const rows of [['.500" DRILL'], ['DRILL .500"'], ["REAMED", '.500"']]) {
    const got = hole(rows, bare);
    assert.deepEqual([got.unit, got.by, got.marks], ["inch", "sizes", { mm: 0, inch: 3, none: 0 }], rows.join(" / "));
    assert.deepEqual(says(got), [["diameter", 0.5, 1, true]], rows.join(" / "));
  }
  const threads = [0, 1, 2].flatMap((i) => [text("3/8", 100 + 100 * i, 199, 7), text("-16", 111.1 + 100 * i, 200)]);
  const got = page(bare, { texts: threads });
  assert.deepEqual([got.unit, got.marks], ["inch", { mm: 0, inch: 2, none: 0 }], "threads in two pieces");
  assert.deepEqual(says(got), Array(3).fill(["note", "thread", 1, false]), "threads in two pieces");
  // A hole of the other unit gets no value, and nothing of it is lost.
  for (const rows of [["DRILL 12 mm"], ["DRILL", "12 mm"]]) {
    const other = hole(rows, both(bare, level('1"', 40, 112, 300), level('1.5"', 400, 508, 300)));
    assert.equal(other.unit, "inch");
    assert.ok(other.sizes.every((s) => !/12/.test(s.text) || (s.value === null && s.look)), rows.join(" / "));
    assert.ok(named(other, "12 mm") && named(other, "DRILL"), rows.join(" / "));
  }
}
// Very many such words do not make the page slow.
for (const [a, b] of [["DRILL", ".250"], ["3/8", "-16"]]) {
  const many = Array.from({ length: 2900 }, (_, i) => [text(a, 6 * (i % 100), 5 + 13 * Math.floor(i / 100), 4), text(b, 6 * (i % 100) + 2, 9 + 13 * Math.floor(i / 100), 4)]).flat();
  const from = performance.now();
  page({ texts: many });
  const took = performance.now() - from;
  assert.ok(took < 8000, `${a}: ${Math.round(took)} ms`);
}
console.log("The words at holes and threads: all as they should be.");
