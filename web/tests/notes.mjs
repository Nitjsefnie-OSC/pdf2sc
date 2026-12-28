// Numbered notes and threads with their count (#17): the numbers of a list of notes, and those inside of it, are no
// sizes, and 3/8-16 threads 5x is a thread that stands five times. Small pages in points, y down. Original code.
// Usage: node web/tests/notes.mjs <built page>

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const { readPage } = await import(pathToFileURL(resolve(process.argv[2], "read.js")).href);
const PAGE = { width: 600, height: 400 };
const text = (t, x, y, height = 10) => ({ text: t, at: [x, y], along: [1, 0], width: 0.52 * height * t.length, height });
const arrow = ([x, y], u) => [[x, y], [x - 8 * u, y + 1.4], [x - 8 * u, y - 1.4]];
// A level dimension of 200 points, with its number above it.
const size = (t, y = 300) => ({ lines: [[[300, y - 60], [300, y + 5]], [[500, y - 60], [500, y + 5]], [[308, y], [492, y]]], fills: [arrow([300, y], -1), arrow([500, y], 1)], texts: [text(t, 390, y - 3)] });
const page = (texts, more = size("80")) => readPage({ arcs: [], pictures: 0, unseen: 0, comments: [], ...more, texts: [...more.texts, ...texts] }, PAGE);
const sizes = (got) => got.sizes.filter((s) => s.kind !== "note").map((s) => s.text);
const why = (got, t) => got.others.find((o) => o.text === t)?.why;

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

const NOTES = [["1.", "BREAK ALL SHARP EDGES .015 MAX"], ["2.", "HEAT TREAT TO 50 HRC"], ["3.", "MACHINE FROM 1.25 PLATE"]];
check("the numbers of a list stand apart from their words", () => {
  const got = page(NOTES.flatMap(([n, words], i) => [text(n, 40, 60 + 16 * i), text(words, 62, 60 + 16 * i)]));
  assert.deepEqual(sizes(got), ["80"]);
  for (const t of NOTES.flat()) assert.equal(why(got, t), "note", t);
});
check("numbers in one text with their words, and lines that go on below", () => {
  const got = page([text("1. DRILL ALL HOLES", 40, 60), text(".250 DEEP", 56, 73), text("2. PLATE", 40, 90), text("1.25 THICK", 56, 103)]);
  assert.deepEqual(got.sizes.map((s) => s.text), ["80"]);
  assert.equal(got.others.filter((o) => o.why === "note").length, 4);
});
check("a line that goes on below its words, numbers apart", () => {
  const got = page([text("1)", 40, 60), text("POLISH THE BORE TO", 62, 60), text("0.4", 62, 73), text("2)", 40, 90), text("PAINT", 62, 90)]);
  assert.deepEqual(sizes(got), ["80"]);
});
check("one note below its title", () => {
  const got = page([text("NOTES:", 40, 44), text("1.", 40, 60), text("DEBURR .010", 62, 60)]);
  assert.deepEqual(sizes(got), ["80"]);
});
check("a list that is numbered from below", () => {
  for (const title of [[], [text("NOTES:", 40, 44)]]) {
    const got = page([...title, ...[["3.", "PAINT"], ["2.", "HEAT TREAT TO 50 HRC"], ["1.", "10 PLACES"]].flatMap(([n, words], i) => [text(n, 40, 60 + 16 * i), text(words, 62, 60 + 16 * i)])]);
    assert.deepEqual(sizes(got), ["80"]);
    for (const t of ["1.", "2.", "3.", "10 PLACES"]) assert.equal(why(got, t), "note", t);
  }
});
check("one note below a longer title", () => {
  for (const title of ["NOTES: UNLESS OTHERWISE SPECIFIED", "GENERAL NOTES (UNLESS OTHERWISE NOTED)", "NOTES, UNLESS OTHERWISE SPECIFIED:"]) {
    assert.deepEqual(sizes(page([text(title, 40, 44), text("1.", 40, 60), text("DEBURR .010", 62, 60)])), ["80"], title);
  }
});
check("a size of 1. or 2. at its line stays a size", () => {
  assert.deepEqual(sizes(page([], size("2."))), ["2."]);
  assert.deepEqual(sizes(page([text("1.", 40, 60), text("2.", 40, 76)], size("2."))).filter((t) => t === "2.").length >= 1, true);
});
check("a size beside the list is not swallowed", () => {
  const got = page([text("1.", 40, 200), text("DEBURR", 62, 200), text("2.", 40, 216), text("PAINT", 62, 216)], size("12.5", 240));
  assert.deepEqual(sizes(got), ["12.5"]);
});

// A size that has a line, a circle or a leader of its own is never a note (review of #20). The list begins at (100, 100).
const TWO = [text("1. DEBURR", 100, 100), text("2. PAINT", 100, 116)];
const APART = [text("1.", 100, 100), text("DEBURR", 120, 100), text("2.", 100, 116), text("PAINT", 120, 116)];
const MORE = size("80");
const add = (...parts) => ({ lines: parts.flatMap((p) => p.lines ?? []), fills: parts.flatMap((p) => p.fills ?? []), arcs: parts.flatMap((p) => p.arcs ?? []), texts: parts.flatMap((p) => p.texts ?? []) });
const circle = (x, y, radius) => ({ centre: [x, y], radius, from: 0, sweep: 2 * Math.PI, ends: [[x + radius, y], [x + radius, y]], dash: false });
// A text at (x, y) with a level leader to a circle, or to an upright edge.
const hole = (t, x, y, edge = false) => {
  const [from, tip] = [x + 5.2 * t.length + 2, x + 5.2 * t.length + 60];
  return { lines: [[[from, y - 3.5], [tip - 8, y - 3.5]], ...(edge ? [[[tip, y - 40], [tip, y + 40]]] : [])], fills: [arrow([tip, y - 3.5], 1)], arcs: edge ? [] : [circle(tip + 20, y - 3.5, 20)], texts: [text(t, x, y)] };
};
// A number at x over its own dimension line from x0 to x1.
const row = (t, x0, x1, y, x) => ({ lines: [[[x0, y - 8], [x0, y + 7]], [[x1, y - 8], [x1, y + 7]], [[x0 + 8, y + 3], [x1 - 8, y + 3]]], fills: [arrow([x0, y + 3], -1), arrow([x1, y + 3], 1)], texts: [text(t, x, y)] });
const joined = (got) => got.sizes.filter((s) => s.kind !== "note" && s.points.length).map((s) => s.text).sort();
for (const [name, list] of [["in one text", TWO], ["with the numbers apart", APART]]) {
  for (const [x, y] of [[172, 116], [172, 100], [100, 132], [116, 132]]) check(`Ø16 with a leader at ${x}, ${y} beside a list ${name}`, () => {
    const got = page(list, add(MORE, hole("Ø16", x, y)));
    assert.deepEqual(joined(got), ["80", "Ø16"]);
    // Each text of the list is a note, or is told beside the size when it stands near it.
    for (const { text: t } of list) assert.ok(why(got, t) === "note" || got.sizes.some((s) => s.text === "Ø16" && s.look && s.hints.some((h) => h.includes(t))), t);
  });
  check(`Ø16 with a leader to an edge, below the words of a list ${name}`, () => assert.deepEqual(sizes(page(list, add(MORE, hole("Ø16", 120, 132, true)))).sort(), ["80", "Ø16"]));
  check(`Ø16 without a line, near a list ${name}, is asked about`, () => {
    for (const [x, y] of [[172, 116], [100, 132]]) assert.ok(page(list, add(MORE, { texts: [text("Ø16", x, y)] })).sizes.some((s) => s.text === "Ø16" && s.look), `${x}, ${y}`);
  });
  check(`three dimensions below a list ${name}`, () => {
    const got = page(list, add(MORE, row("12.5", 90, 150, 134, 110), row("25", 90, 150, 153, 110), row("30", 90, 150, 172, 110)));
    assert.deepEqual(joined(got), ["12.5", "25", "30", "80"]);
    assert.ok(!got.others.some((o) => o.why === "line"));
  });
}
// A thread or a chamfer has no size, but with a leader of its own it is no note of the list either (#17).
for (const [name, list] of [["in one text", TWO], ["with the numbers apart", APART]]) {
  for (const [t, x, y, edge] of [["4X M6", 172, 116], ["4X M6", 120, 132], ["3/8-16 5x", 120, 132], ["2 x 45°", 120, 132, true], ["2 x 45°", 172, 100, true]]) check(`${t} with a leader at ${x}, ${y} beside a list ${name}`, () => {
    const got = page(list, add(MORE, hole(t, x, y, edge)));
    assert.deepEqual(got.sizes.map((s) => s.text).sort(), [t, "80"].sort());
    assert.equal(why(got, t), undefined);
  });
  check(`a thread in the words of a list ${name} stays a note`, () => {
    const got = page([...list, text("M6 x 1", 120, 132)], MORE);
    assert.deepEqual(got.sizes.map((s) => s.text), ["80"]);
  });
}
// A leader without an arrow: a plain line from the text to a circle, or to an edge (#17).
const plain = (t, x, y, edge) => ({ ...hole(t, x, y, edge), fills: [], lines: [[[x + 5.2 * t.length + 2, y - 3.5], [x + 5.2 * t.length + 60, y - 3.5]], ...hole(t, x, y, edge).lines.slice(1)] });
for (const [name, list] of [["in one text", TWO], ["with the numbers apart", APART]]) {
  for (const [x, y, edge] of [[120, 132], [120, 132, true], [172, 116]]) check(`Ø16 with a leader without an arrow at ${x}, ${y}${edge ? " to an edge" : ""} beside a list ${name} is asked about`, () => {
    const got = page(list, add(MORE, plain("Ø16", x, y, edge)));
    assert.ok(got.sizes.some((s) => s.text === "Ø16" && s.look), JSON.stringify(got.sizes.map((s) => s.text)));
  });
  check(`a list ${name} in a box, or with a line under its words, stays a list`, () => {
    const box = [[[94, 84], [240, 84]], [[94, 140], [240, 140]], [[94, 84], [94, 140]], [[240, 84], [240, 140]], [[120, 134], [160, 134]]];
    assert.deepEqual(sizes(page([...list, text(".015 MAX", 120, 132)], add(MORE, { lines: box }))), ["80"]);
  });
}
check("1. and 2. at their own dimension lines, with a word behind each", () => {
  const got = page([text("BORE", 128, 100), text("BORE", 128, 160)], add(MORE, row("1.", 80, 140, 100, 106), row("2.", 80, 140, 160, 106)));
  assert.deepEqual(joined(got), ["1.", "2.", "80"]);
});
check("many lists beside each other do not make the page slow", () => {
  const many = [40, 60].flatMap((y, k) => Array.from({ length: 800 }, (_, i) => text(`${k + 1}. AB`, 40 + 40 * i, y)));
  const from = performance.now();
  page(many);
  assert.ok(performance.now() - from < 5000);
});

const thread = (t) => page([text(t, 40, 60)]).sizes.filter((s) => s.kind === "note").map((s) => [s.about, s.count, s.text])[0];
const THREADS = [["3/8-16 threads 5x", 5], ["3/8-16 5x", 5], ["3/8-16", 1], ["4X 1/4-20 UNC", 4], ["1/4-20 UNC-2B 6 PLACES", 6], ["5/16-24 UNF (3X)", 3], ["#10-32 4x", 4], ["1-1/8-12 UNF 2X", 2],
  ["M6 4X", 4], ["4X M6 x 1", 4], ["M8 x 1.25 THRU 2X", 2], ["M20 x 1.5 - 6g", 1], ["M6 TAP 3 HOLES", 3], ["1/4 NPT 2X", 2], ["2x 1/8 NPT", 2], ["1/2 pipe thread 2x", 2], ["G 1/4 2X", 2],
  ["M6-5X", 5], ["M6 x 1-5X", 5], ["3/8-16-5X", 5], ["1/4-20 UNC-2B-4X", 4], ["M6-2 PLACES", 2], ["TAP 10 - 32", 1], ["M6 (4X)", 4], ["M6, 4 PLACES", 4]];
for (const [t, n] of THREADS) check(t, () => assert.deepEqual(thread(t), ["thread", n, t]));
for (const t of ["3/8", "2X 3/8", "1-1/2", "12-14", "Ø3/8 5X", "10 x 60", "1/2-13/16"]) check(`${t} is no thread`, () => assert.notEqual(thread(t)?.[0], "thread"));
// Without a pitch the word THREAD or TAP makes no thread of a length or of a drill.
for (const [t, value] of [["1.25 THREAD LENGTH", 1.25], [".75 TAP DEPTH", 0.75], [".50 THREADED", 0.5], ["1/2 THREAD", 0.5], [".312 TAP DRILL", 0.312]]) check(`${t} at a dimension line keeps its value`, () => {
  const [got] = page([], add(row(t, 60, 300, 200, 120), { texts: [text("DIMENSIONS IN INCHES", 40, 380)] })).sizes;
  assert.deepEqual([got.kind, got.value, got.points.length, got.look], ["length", value, 2, true]);
});
for (const [t, value] of [["5/16 TAP DRILL", 0.3125], [".312 TAP DRILL", 0.312]]) check(`${t} at a hole keeps its value`, () => {
  const [got] = page([], add(hole(t, 60, 200), { texts: [text("DIMENSIONS IN INCHES", 40, 380)] })).sizes;
  assert.deepEqual([got.kind, got.value, got.points.length, got.look], ["diameter", value, 3, true]);
});
check("a drill or a length behind a thread is asked about", () => {
  for (const t of ["3/8-16 TAP DRILL .312", "M8 THREAD LENGTH 20"]) {
    const [got] = page([text(t, 40, 60)], add({})).sizes;
    assert.deepEqual([got.about, got.look, got.hints.length], ["thread", true, 1], t);
  }
});

// A count that is not clear is said, as for a size.
const UNCLEAR = [["4X 3/8-16 UNC 2 PLACES", 1, "4, 2"], ["3/8-16 0X", 1, "0"], ["1/4-20 UNC 2X .50 DEEP", 1, "2X .50"], ["3/8-16 threads 5x TYP", 5, "TYP"], ["3/8-16 UNC-2B 4 HOLES EQ SP", 4, "EQ SP"], ["3/8-16 UNC TYP", 1, "TYP"],
  ["3/8-16 threads x5", 1, "5"], ["3/8-16 THREAD (5)", 1, "5"], ["3/8-16 THREADS, 5 REQD", 1, "5"], ["3/8-16 threads five", 1, "FIVE"], ["M6 TAP TWO HOLES", 1, "TWO"], ["10 - 32 TAP", 1, "a range from 10 to 32"], ["10 - 24 THREADED", 1, "a range from 10 to 24"], ["10 - 32 TAP 2X", 2, "a range from 10 to 32"], ["2X 4X M6", 1, "2, 4"], ["M6 x 1 (4)", 1, "4"], ["10-32 THREADS", 1, "a range from 10 to 32"], ["1.5-2 THREADS", 1, "a range from 1.5 to 2"]];
for (const [t, n, words] of UNCLEAR) check(`${t}: the count is asked about`, () => {
  const got = page([text(t, 40, 60)], add({})).sizes[0];
  assert.deepEqual([got.kind, got.about, got.count, got.look], ["note", "thread", n, true]);
  assert.ok(got.hints.some((h) => h.includes(words)), got.hints.join());
  assert.ok(got.sure < 0.9);
});
// The number behind a dash can be the pitch, when no pitch stands before it: it never becomes the count without a word.
const PITCHES = [["G 1/2-14 HOLES", 14], ["G 1/4-19 PLACES", 19], ["G 1/2 -14 HOLES", 14], ["1/2 NPT-14 HOLES", 14], ["1/2 NPT - 14 HOLES", 14], ["3/4 NPT-14 HOLES", 14], ["1/2 BSP-14 PLACES", 14], ["1/2 PIPE THREAD-14 HOLES", 14], ["TAP G 1/2-14 HOLES", 14], ["M12-2 HOLES", 2], ["M10-1 HOLES", 1], ["M12-2 PLACES", 2]];
for (const [t, n] of PITCHES) check(`${t}: ${n} can be the pitch, and is asked about`, () => {
  const got = page([text(t, 40, 60)], add({})).sizes[0];
  assert.deepEqual([got.kind, got.about, got.count, got.look], ["note", "thread", 1, true]);
  assert.ok(got.hints.some((h) => h.startsWith(`How many times is not clear: ${n}.`) && h.includes("pitch")), got.hints.join());
});
for (const [t, n] of [["1/2-14 NPT-4 HOLES", 4], ["1/2 NPT 4 HOLES", 4], ["G 1/2 4 HOLES", 4], ["1/4-20 UNC-4 HOLES", 4], ["M12 x 1.75-2 HOLES", 2], ["M12-6H-2 HOLES", 2], ["M12-2X", 2], ["7BA-4 HOLES", 4]]) check(`${t}: the count is clear`, () => {
  const got = page([text(t, 40, 60)], add({})).sizes[0];
  assert.deepEqual([got.about, got.count, got.look], ["thread", n, false], got.hints.join());
});
const { parts, propose } = await import(pathToFileURL(resolve(process.argv[2], "proposals.js")).href);
check("a thread with a count that is not clear stands under the texts to look at", () => {
  const [work, result] = [{ drawing: { title_block: {} }, dimensions: [] }, page([text("3/8-16 5x", 40, 60), text("4X 3/8-16 UNC 2 PLACES", 40, 160)], add({}))];
  propose(work, { ...result, scale: { state: "none" } });
  assert.deepEqual(parts(work.dimensions, work.drawing).map(([head, list]) => [head.split(" ")[0], ...list.map(([d]) => d.text)]), [["Look", "4X 3/8-16 UNC 2 PLACES"], ["These", "3/8-16 5x"]]);
});
check("a range with spaces before THREADED is no thread, and is asked about", () => {
  const [got] = page([], add(row("20 - 25 THREADED", 60, 300, 200, 120), { texts: [text("DIMENSIONS IN MM", 40, 380)] })).sizes;
  assert.deepEqual([got.kind, got.value, got.points.length, got.look], ["length", 20, 2, true]);
});
for (const t of ["M8 x 1.25 THRU", "1/4-20 UNC-2B .50 DEEP", "M8 x 1.25 - 6H", "TR 20 x 4", "G 1/4"]) check(`${t}: no count is left over`, () => {
  assert.ok(!page([text(t, 40, 60)], add({})).sizes[0].hints.some((h) => h.startsWith("How many")));
});
// A list of parts without a line around it (#135). Its rows: the words of each column, at x 40, 90 and 170.
const PARTS = [["ITEM", "PART NO", "NAME"], ["1", "4471-02", "PLATE"], ["2", "91251", "SCREW"], ["3", "10.250", "PIN"]];
const partsAt = (rows, y = 60) => rows.flatMap((row, i) => row.map((t, k) => t && text(t, [40, 90, 170][k], y + 16 * i)).filter(Boolean));
check("the numbers in a list of parts without lines", () => {
  for (const rows of [PARTS, [...PARTS.slice(1).reverse(), PARTS[0]], [["QTY", "P/N", "DESCRIPTION"], ...PARTS.slice(1)], [["POS.", "TEILE-NR.", "BENENNUNG"], ...PARTS.slice(1)], [PARTS[0], ["1", "91251", ""], ["2", "10.250", ""]]]) {
    const got = page(partsAt(rows));
    assert.deepEqual(sizes(got), ["80"], rows[0].join());
    for (const t of rows.flat().filter(Boolean)) assert.equal(why(got, t), "table", t);
  }
});
check("a size at its line below a list of parts stays one, and so does one that stands apart", () => {
  assert.deepEqual(joined(page(partsAt(PARTS), add(size("80"), row("12.5", 40, 140, 124, 80)))), ["12.5", "80"]);
  assert.ok(sizes(page([...partsAt(PARTS), text("12.5", 90, 170)])).includes("12.5"));
});
check("words that are no head of a list of parts take no size", () => {
  for (const head of [["PART", "SEE", "NAME"], ["ITEM", "", ""], ["", "PART NO", ""], ["", "MATERIAL", "NAME"]]) assert.ok(sizes(page(partsAt([head, ...PARTS.slice(1)]))).includes("91251"), head.join());
});
const { showCount } = await import(pathToFileURL(resolve(process.argv[2], "values.js")).href);
check("the count of a thread stands once in its row", () => {
  for (const t of ["3/8-16 threads 5x", "5X M6", "M6 5 PLACES"]) assert.equal(showCount({ kind: "note", count: 5, text: t }), "", t);
  assert.deepEqual([showCount({ kind: "note", count: 5, text: "15X M6" }), showCount({ kind: "note", count: 5, text: "M5" }), showCount({ kind: "length", count: 5, text: "5" }), showCount({ kind: "note", count: 1, text: "M6" })], ["5 x", "5 x", "5 x", ""]);
  // The size of a metric thread before its pitch is no count (#27).
  for (const [count, t] of [[8, "M8 x 1.25"], [4, "M4 x 0.7"], [8, "6X M8 x 1.25"], [20, "TR 20 x 4"], [20, "TR20x4"], [8, "M 8 x 1.25"], [4, "14 CLEARANCE HOLES FOR M6"], [4, "M4 CLEARANCE HOLES"]]) assert.equal(showCount({ kind: "note", count, text: t }), `${count} x`, `${count} times ${t}`);
  for (const [count, t] of [[6, "6X M8 x 1.25"], [8, "8X M8 x 1.25"], [5, "M6-5X"], [2, "1/4-20 UNC (2X)"], [4, "4 CLEARANCE HOLES FOR M6"], [4, "4 Clearance holes M6"]]) assert.equal(showCount({ kind: "note", count, text: t }), "", `${count} times ${t}`);
});
for (const t of ["4 HOLES 3/8-16 UNC", "4 HOLES, M6", "4 PLCS 1/4-20 UNC-2B"]) check(`${t} is a thread four times`, () => assert.deepEqual(thread(t), ["thread", 4, t]));
for (const [t] of THREADS) check(`${t} has nothing to ask`, () => assert.equal(page([text(t, 40, 60)]).sizes.find((s) => s.kind === "note").look, false));
// The worker gets the reader as a list of modules (engine.js): one that is missing there stops every drawing in a browser.
const file = (name) => readFile(resolve(process.argv[2], name), "utf8");
const named = (code, before) => [...code.matchAll(before)].map((m) => m[1]);
const loaded = named((await file("engine.js")).match(/const READING = \[(.*)\];/)[1], /"([^"?]+)[^"]*"/g);
const imports = await Promise.all(loaded.map(async (name) => named(await file(name), /from "\.\/([^"?]+)/g)));
check("the worker has each module of the reader, after those that it imports", () => {
  loaded.forEach((name, i) => imports[i].forEach((other) => assert.ok(loaded.slice(0, i).includes(other), `${name} needs ${other}`)));
});
console.log(`numbered notes and threads: ${count} checks ok`);
