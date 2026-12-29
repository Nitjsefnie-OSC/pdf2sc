// Tolerance frames on a scan (#111): each of the 14 symbols is read or has a "?", and is never left out; what is no symbol has
// a "?" too. And a PDF whose letters are lines, with a few real words, is read as a picture.
// Usage: node web/tests/scan-frames.mjs <built page> <folder> <chrome> <part: 0 to 5>. Original code, no packages.

import assert from "node:assert/strict";
import { pages } from "./files.mjs";
import { begin } from "./hands.mjs";
import { painter, paintIn, readScan, recognizer, sheetOf } from "./scan-hands.mjs";
import { blurred, greyed, turned } from "./scan-worse.mjs";
import { digits, framePdf, SHAPES, STRANGE } from "./symbol-sheets.mjs";

const part = Number(process.argv[5]);
const recognize = await recognizer();
const { paint, file, end } = await painter(`scan-frames-${part}`);
const problems = [];
const page = (pic, dpi) => ({ width: (pic.w * 72) / dpi, height: (pic.h * 72) / dpi, unit: "pt" });
const PLATE = { level: [120, 75], upright: [60, 34], words: [[60, 380, 12, "MATERIAL STEEL SCALE"]] };

// The frames that the reader gives for these, in two columns: [their texts, all sizes].
async function read(name, frames, dpi, worse = (pic) => pic) {
  const drawn = frames.map(([shape, texts], i) => framePdf(shape, texts, [450 + 200 * (i % 2), 555 - 38 * Math.floor(i / 2)])).join("\n");
  const pic = worse(await paint(await file(`${name}.pdf`, sheetOf({ ...PLATE, drawn })), "pdf", dpi));
  const got = readScan(pic, page(pic, dpi), recognize, 0);
  assert.equal(got.state, "read", name);
  // From left to right in rows: as they were drawn.
  const said = got.others.filter((o) => o.why === "frame").map(({ text, box }) => ({ text, at: Math.round((595 - box[2][1]) / 38) * -10 + (Math.min(...box.map((p) => p[0])) > 600 ? 1 : 0) })).sort((a, b) => a.at - b.at).map((o) => o.text.replace(/ (?=[ⒻⓁⓂ])/g, ""));
  return { said, got };
}
const marked = (text) => text.includes("?");

// All symbols, in two forms, clean and worse. Not one is lost, not one is another one without a mark, and few are not known.
const HOW = [["300 dpi", 300, 14, undefined], ["200 dpi", 200, 12, undefined], ["300 dpi, grey, blurred, askew", 300, 12, (pic) => greyed(blurred(turned(pic, 0.4)))]];
async function symbols([how, dpi, least, worse]) {
  for (const form of [0, 1]) {
    const all = Object.entries(SHAPES).map(([s, forms]) => [s, forms[form] ?? forms[0]]);
    const { said, got } = await read(`symbols-${form}`, all.map(([, shape]) => [shape, ["0.05", "A", "B"]]), dpi, worse);
    let right = 0;
    if (said.length !== all.length) problems.push(`${how}, form ${form}: ${said.length} frames of ${all.length}: ${said.join("; ")}`);
    else all.forEach(([s], i) => {
      if (said[i] === `${s} | 0.05 | A | B`) right += 1;
      else if (!marked(said[i])) problems.push(`${how}, form ${form}: ${s} is shown as ${said[i]}`);
    });
    if (right < least) problems.push(`${how}, form ${form}: only ${right} right: ${said.join("; ")}`);
    if (got.sizes.some((g) => g.value === 0.05)) problems.push(`${how}: a tolerance became a size`);
    console.log(`${how}, form ${form}: ${right} of ${all.length} right`);
  }
}

// What is no symbol: a "?" in the first cell, and the rest of the frame stays. A sign that reads as a letter, as a countersink
// does as V, can begin the row of a table too: then it is no frame, and its number is a size with a mark. Nothing is lost.
async function others() {
  const strange = Object.entries(STRANGE);
  for (const dpi of [200, 300]) {
    const { said, got } = await read("strange", strange.map(([, shape]) => [shape, ["0.05", "A"]]), dpi);
    const loose = got.sizes.filter((g) => g.value === 0.05);
    console.log(`strange, ${dpi} dpi: ${said.length} frames, ${loose.length} sizes`);
    if (said.length + loose.length !== strange.length || said.length < 5) problems.push(`strange, ${dpi} dpi: ${said.length} frames and ${loose.length} sizes of ${strange.length}: ${said.join("; ")}`);
    for (const t of said) if (!/^\? \| 0\.05( \| A)? \(tolerance, not read\)$/.test(t)) problems.push(`strange, ${dpi} dpi: ${t}`);
    if (loose.some((g) => !g.look || g.sure >= 0.8)) problems.push(`strange, ${dpi} dpi: a size without a mark`);
  }

  // A point that is read as a comma: at 200 dpi .010 can come out as ,010. That has a "?" too.
  for (const dpi of [200, 300]) for (const high of [17, 18, 20, 22]) {
    const pic = await paint(await file("point.pdf", sheetOf({ ...PLATE, drawn: framePdf(SHAPES["⌓"][0], [".010", "A", "B", "C"], [450, 555], { high }) })), "pdf", dpi);
    const texts = readScan(pic, page(pic, dpi), recognize, 0).others.filter((o) => o.why === "frame").map((o) => o.text);
    if (process.argv.includes("-v")) console.log(`.010, ${dpi} dpi, ${high} points high: ${texts.join("; ")}`);
    if (!texts.length || texts.some((t) => t !== "⌓ | .010 | A | B | C" && !marked(t))) problems.push(`.010, ${dpi} dpi, ${high} points high: ${texts.join("; ") || "no frame"}`);
  }

  // The letters in circles, and a line that runs through a frame: a cell that is lost is said.
  const circled = [["M", "Ⓜ"], ["L", "Ⓛ"], ["F", "Ⓕ"]];
  const { said } = await read("circled", circled.map(([letter]) => [SHAPES["⌖"][0], [["0.1", letter], "A"]]), 300);
  circled.forEach(([, sign], i) => {
    if (said[i] !== `⌖ | 0.1${sign} | A`) problems.push(`${sign}: ${said[i]}`);
  });
  for (const [name, more] of [["the last cell", "505 540 m 580 600 l S"], ["the first cell", "440 540 m 480 590 l S"]]) {
    const pic = await paint(await file("crossed.pdf", sheetOf({ ...PLATE, drawn: `${framePdf(SHAPES["⟂"][0], ["0.05", "A", "B"], [450, 555])}\n${more}` })), "pdf", 300);
    const texts = readScan(pic, page(pic, 300), recognize, 0).others.filter((o) => o.why === "frame").map((o) => o.text);
    if (texts.some((t) => t !== "⟂ | 0.05 | A | B" && !marked(t))) problems.push(`a line through ${name}: ${texts.join("; ")}`);
  }
}

// Frames on their side are not read cell by cell: whatever comes out of them has a "?".
async function onSide() {
  for (const dpi of [200, 300]) {
    const drawn = Object.values(SHAPES).map(([shape], i) => `q 0 1 -1 0 ${500 + 45 * (i % 7)} ${260 + 160 * Math.floor(i / 7)} cm ${framePdf(shape, ["0.05", "A", "B"], [0, 0])} Q`).join("\n");
    const pic = await paint(await file("side.pdf", sheetOf({ level: PLATE.level, words: PLATE.words, drawn })), "pdf", dpi);
    const bare = readScan(pic, page(pic, dpi), recognize, 0).others.filter((o) => o.why === "frame" && !marked(o.text)).map((o) => o.text);
    if (bare.length) problems.push(`on its side, ${dpi} dpi, without a mark: ${bare.join("; ")}`);
  }
}

// The page itself. The digits are strokes; so many words are text.
const WORDS = ["FLANGE", "MATERIAL STEEL", "SCALE 1:1", "SHEET 1", "DRAWN 7", "REV A", "PART 12", "ALL OVER", "DEBURR", "MM", "FINISH", "NOTE"];
// The real texts of the file stay in the list when the person turns the sheet, on its head and back.
async function turnedAgain(h, words) {
  for (const way of ["on its head", "and back"]) {
    await h.run(`document.querySelector('[data-step="1"]').click()`);
    for (let i = 0; i < 2; i += 1) await h.click("turn-right");
    await h.until(`/^The page has read the drawing again/.test(${h.id("status")}.textContent) && !${h.id("view")}.inert`, 130_000);
    await h.run(`document.querySelector('[data-step="2"]').click()`);
    const others = await h.run(`${h.id("others-list")}.textContent`);
    const lost = words.filter((w) => !others.includes(w));
    if (lost.length) problems.push(`turned ${way}: ${lost.join(", ")} went away: ${others}`);
  }
}
async function drawnLetters() {
  const h = await begin("scan-frames-page");
  for (const count of [5, 12]) {
    const text = WORDS.slice(0, count).map((t, i) => `BT /F1 9 Tf ${560 + 110 * (i % 2)} ${30 + 14 * Math.floor(i / 2)} Td (${t}) Tj ET`);
    const across = (value, x, y, long) => [`${x} ${y} m ${x + long} ${y} l S`, ...[[x, 1], [x + long, -1]].map(([u, s]) => `${u} ${y} m ${u + 9 * s} ${y + 1.6} l ${u + 9 * s} ${y - 1.6} l f ${u} ${y - 8} m ${u} ${y + 5} l S`), digits(value, [x + long / 2 - 9, y + 4], 8)];
    const drawn = [...across(120, 60, 500, 340.16), ...across(75, 60, 440, 212.6), ...across(142, 60, 380, 402.52), ...across(150, 60, 320, 425.2), ...across(107, 60, 260, 303.31), ...text].join("\n");
    const bytes = pages(1, `1 w ${drawn}`, { box: "0 0 842 595", resources: "/Font << /F1 4 0 R >>", more: ["<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"] });
    if (count === 5) await paintIn(h, bytes, "pdf", 72); // it can be painted at all
    await h.load();
    await h.choose(await h.file(`drawn-${count}.pdf`, bytes));
    await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`, 130_000);
    const says = await h.text("reading-text");
    if (!/scan or a picture|read from this scan/.test(says)) problems.push(`${count} words of text: ${says}`);
    const rows = await h.rows();
    const read = [120, 75, 142, 150, 107].filter((v) => rows.some((r) => r.includes(`${v} mm`))).length;
    if (read < 3) problems.push(`${count} words of text: only ${read} of 5 sizes: ${rows.join("; ")}`);
    if (!rows.every((r) => /not confirmed/.test(r))) problems.push(`${count} words of text: a size without a mark: ${rows.join("; ")}`);
    console.log(`${count} words of text: ${read} of 5 sizes. ${says.slice(0, 60)}`);
    if (count === 5) await turnedAgain(h, WORDS.slice(0, count));
  }
  await h.end();
}

try {
  await [...HOW.map((how) => () => symbols(how)), others, onSide, drawnLetters][part]();
} finally {
  await end();
}
assert.deepEqual(problems, []);
console.log(`Tolerance frames on a scan, part ${part}: ok`);
process.exit(0); // the core keeps a handle open
