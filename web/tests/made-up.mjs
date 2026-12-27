// No text of a drawing is lost in silence (#6): some hundreds of made-up texts, with and without digits, stand
// beside, above and below a size, or far from it. Near it, the size is never offered with "Confirm all that fit",
// and the text is shown beside it or is a row of its own. Everywhere, each text of the page is in a size, beside one,
// or in the list whose number the page says in sight. What is "near" and what is "shown" is worked out here again,
// without the modules of the reader. The texts come from a fixed row of numbers, so that each run is the same.
// Usage: node web/tests/made-up.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { H, L, leftOut, put, read, sheet } from "./sheet.mjs";

let state = 20_261_226;
const random = () => {
  state = (Math.imul(state, 1_103_515_245) + 12_345) & 0x7fffffff;
  return state / 0x80000000;
};
const pick = (list) => list[Math.floor(random() * list.length)];
const many = (n, f) => Array.from({ length: n }, f).join("");

const LETTERS = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
const digits = () => many(1 + Math.floor(random() * 3), () => pick("0123456789"));
const word = () => many(1 + Math.floor(random() * 8), () => pick(LETTERS));
const number = () => pick([digits, () => `${digits()}.${digits()}`, () => `.${digits()}`, () => `${digits()}/${digits()}`, () => `${digits()},${digits()}`])();
const sign = () => pick(["±", "+", "-", "Ø", "R", "(", ")", "/", "*", "#", "~", "°", "\"", "[", "]", ":", "=", "<", ">", "X", "x", "@", "&", "%", "µ", "Δ", "↧", "⌴", "é"]);
const piece = () => pick([word, number, number, sign, () => `${sign()}${number()}`, () => `${number()}${sign()}`, () => `${word()}${digits()}`])();
const madeUp = () => many(1 + Math.floor(random() * 4), () => `${piece()}${pick([" ", " ", ""])}`).trim();
// Those of the review, and others that stand on real drawings.
const KNOWN = ["±0.1 TYP", "±0.1 MAX", "±0.1 (2X)", "+0.1/-0.2 TYP", "TOL 0.1", "2 PL", "SEE NOTE 3", "H7/g6", "H7 (+0.021 0)", "+0.021/0 TYP", "4X THRU", "ON 60 B.C.", "4 HOLES EQ SP", "AFTER PLATING", "BEFORE", "A", "3", "33", "*", "-", ".", "(33)", "REAM", "GRIND", "ISO 2768-m", "1.6", "N7", "SCALE 2:1", "DETAIL A", "NOTE: 2 DEEP", "1) SEE SHEET 2", "M6", "R5", "45°", "THRU", "±0.1", "4X", "[2.362]", "60", "\ue001", "\ue001 0.5", "\ufffd"];

const bare = (s) => s.replace(/[\u0000-\u001f\ue000-\uf8ff\ufffd]/g, "?").replace(/\s+/g, "");
const boxOf = (t) => [t.at[0], t.at[1] - 0.8 * t.height, t.at[0] + t.width, t.at[1] + 0.1 * t.height];
const covers = (box, [x, y]) => {
  const [xs, ys] = [box.map((p) => p[0]), box.map((p) => p[1])];
  return x > Math.min(...xs) && x < Math.max(...xs) && y > Math.min(...ys) && y < Math.max(...ys);
};
const gap = (a, b) => [Math.max(0, a[0] - b[2], b[0] - a[2]), Math.max(0, a[1] - b[3], b[1] - a[3])];

// All that a person sees of a size: its number, tolerance, count, name and hints.
const seen = (d, hints) => bare([d.count > 1 ? `${d.count} x` : "", d.text, d.value, JSON.stringify(d.tolerance), d.words, ...hints, d.text, d.words].join(" "));

// Is it there as a whole, or, when a line of the drawing runs through it, word by word? (33) is told as 33 for
// reference, [33] as 33 in brackets, 33R as R33, and the sign of a counterbore as this word.
const holds = (row, text) => row.includes(bare(text)) || (/forreference|squarebrackets|counterbore|countersink/.test(row) && row.includes(bare(text).replace(/[()[\]⌴⌵]/g, ""))) || row.includes(bare(text).replace(/^([\d.,]+)R$/, "R$1")) || (/ /.test(text) && text.split(/ +/).every((t) => row.includes(bare(t))));
const shown = (text, { rows, others }) => [...rows, ...others].some((r) => holds(r, text)) || (/ /.test(text) && text.split(/ +/).every((t) => [...rows, ...others].some((r) => r.includes(bare(t)))));

const failures = [];
const kinds = new Map();
let near = 0;
let all = 0;

function check(text, how, right, down, height, turn) {
  all += 1;
  const content = sheet(how.hole ? "Ø20" : "60", [], how);
  const host = content.texts.at(-1);
  const made = put(text, host.at[0] + right, host.at[1] + down, height);
  if (turn) made.along = [0, -1];
  content.texts.push(made);
  const { result, work, offered, hints } = read(content);
  const name = `${JSON.stringify(text)} ${how.hole ? "at Ø20" : "at 60"}, ${right.toFixed(1)} right, ${down.toFixed(1)} down${turn ? ", turned" : ""}`;
  const fail = (why) => failures.push(`${name}: ${why}`);

  const rows = work.dimensions.map((d) => seen(d, hints.get(d.id) ?? []));
  const others = result.others.map((o) => bare(o.text));
  const it = shown(text, { rows, others });
  // Pieces that touch are one text on the drawing, and are read as one: 60 and ±0.1 right behind it.
  const box = turn ? [made.at[0] - 0.8 * height, made.at[1] - made.width, made.at[0] + 0.1 * height, made.at[1]] : boxOf(made);
  const [along, across] = gap(box, boxOf(host));
  const joined = !turn && Math.abs(down) < 2 && along < 0.7 * 10;
  if (!it && !joined) fail("it is nowhere");

  // In sight: the number that the page says is the number of the texts in the list.
  if (leftOut().length !== result.others.filter((o) => o.why !== "line").length) fail("the number in sight is not that of the list");

  const isNear = along / 30 + across / 15 < 0.95;
  if (!isNear) return;
  near += 1;
  const at = [host.at[0] + host.width / 2, host.at[1] - 0.35 * host.height];
  const i = result.sizes.findIndex((s) => covers(s.box, at));
  const d = work.dimensions[i];
  const row = d && rows[i];
  // A thread, a depth or a chamfer is read in full, as a note of its own, and stands in the list as a row.
  const note = work.dimensions.find((x) => x.kind === "note" && bare(x.text).includes(bare(text)));
  // A size that stands there by itself and fits a line or an angle of its own is read in full too.
  const own = [(box[0] + box[2]) / 2, (box[1] + box[3]) / 2];
  const placed = result.sizes.some((x, k) => k !== i && covers(x.box, own) && x.fits === true && bare(x.text) === bare(text));
  // The dimension line cuts a turned text in two: then the part that is near is told, and the other one is in the list.
  const beside = Boolean(row && (holds(row, text) || (turn && text.split(/ +/).some((t) => row.includes(`stands${bare(t)}`)))));
  kinds.set(note ? "note" : placed ? "size" : beside ? "beside" : "other", (kinds.get(note ? "note" : placed ? "size" : beside ? "beside" : "other") ?? 0) + 1);
  if (note || placed) return;
  // Read as one text that is no size, such as "60 SCALE 2:1": then it is in the list, and its line is told.
  if (!d) {
    if (!joined || !others.some((o) => holds(o, text)) || !(how.hole || result.others.some((o) => o.why === "line"))) fail("the size is gone");
    return;
  }
  // Taken in full: a tolerance, a count, a fraction or a word that changes nothing right behind the number, or its
  // second unit.
  const taken = (joined && (/^(?:THRU|mm|\d+\/\d+)$/.test(text) || d.tolerance || d.count > 1)) || row.includes("Besideitstandsthesamesize");
  if (offered.includes(d) && !taken) fail(`the size is offered with the others: ${row}`);
  if (!beside && !joined) fail(`it is not shown beside the size: ${row}`);
}

const texts = [...KNOWN];
while (texts.length < 400) {
  const t = madeUp();
  if (t && !texts.includes(t)) texts.push(t);
}
for (const text of texts) {
  for (const how of [L, H]) {
    const end = how.hole ? 19 : 11.2;
    const height = pick([7, 10, 10, 12]);
    check(text, how, end + 6.5 + random() * 12, pick([0, 0, -3, 3]), height); // behind the number
    check(text, how, random() * 6, height + 2 + random() * 5, height); // below it
    check(text, how, random() * 6, -11 - random() * 5, height); // above it
    check(text, how, end + 1 + random() * 5, 0, 10); // so near that both can be one text
    check(text, how, 60 + random() * 150, 60 + random() * 60, height); // far from it
  }
  check(text, L, 26 + random() * 6, 6, 10, true); // in another direction
}

// Many on one page: each is somewhere, and the number in sight counts those that are in no size.
for (let k = 0; k < 20; k += 1) {
  const list = texts.slice(k * 20, k * 20 + 20);
  const content = sheet("60", [], { ...L, more: list.map((t, i) => put(t, 330 + 160 * (i % 3), 60 + 34 * Math.floor(i / 3), 8)) });
  const { result, work, hints } = read(content);
  const rows = work.dimensions.map((d) => seen(d, hints.get(d.id) ?? []));
  const others = result.others.map((o) => bare(o.text));
  for (const t of content.texts) if (!shown(t.text, { rows, others })) failures.push(`page ${k}: ${JSON.stringify(t.text)} is nowhere`);
  assert.equal(leftOut().length, result.others.filter((o) => o.why !== "line").length);
}

assert.ok(texts.length >= 400 && near > 1500, `${texts.length} texts, ${near} near`);
if (failures.length) {
  console.error(`${failures.length} of ${all} failed\n${failures.slice(0, 40).join("\n")}`);
  process.exit(1);
}
console.log(`${texts.length} made-up texts at ${all} places, ${near} of them near a size: none is lost (${[...kinds].map(([a, b]) => `${a} ${b}`).join(", ")})`);
