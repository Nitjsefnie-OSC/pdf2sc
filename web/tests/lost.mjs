// No part of a callout is lost without a word (#47). A program puts callouts together from parts: a count, a sign, a
// number, a tolerance or two limits, a unit, a depth with limits of its own, a second depth, a counterbore, a note; in
// one row or in more, as one text or in pieces. It knows what each part says. A size that is offered with "Confirm all
// that fit" has to say all of it, and what is left out has to stand in its row. What is "shown" is worked out here,
// without the modules of the reader. All numbers are made up, from a fixed row, so that each run is the same.
// Usage: node web/tests/lost.mjs <built page> [a second built page] [-v] [--seed=n]: with a second page, both are counted, for a
// table before and after a change. Original code, no packages.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { H, L, put, read, sheet } from "./sheet.mjs";

const verbose = process.argv.includes("-v");
const only = process.argv.includes("--count"); // counts and checks nothing: for the second page
const [, other] = process.argv.slice(2).filter((a) => !a.startsWith("-"));
const MANY = 1500;

let state = Number(process.argv.find((a) => a.startsWith("--seed="))?.slice(7) ?? 47);
const random = () => {
  state = (Math.imul(state, 1_103_515_245) + 12_345) & 0x7fffffff;
  return state / 0x80000000;
};
const pick = (list) => list[Math.floor(random() * list.length)];

const UNITS = {
  mm: { size: 20, length: 60, form: (n) => String(Number(n.toFixed(2))), limit: (n) => n.toFixed(2), step: 0.01, deep: () => 6 + Math.floor(random() * 60) / 2, sign: " mm", title: ["120", "70", "DIMENSIONS IN MM"] },
  inch: { size: 0.787, length: 2.362, form: (n) => n.toFixed(3).replace(/^0/, ""), limit: (n) => n.toFixed(3).replace(/^0/, ""), step: 0.001, deep: () => 0.25 + Math.floor(random() * 60) / 80, sign: '"', title: ["4.724", "2.756", "DIMENSIONS IN INCHES"] },
};

// A tolerance of the number n: {parts, upper, lower}. A part is a text, or two texts above each other.
function tolerance(u, n, form) {
  const [a, b] = [1 + Math.floor(random() * 9), 1 + Math.floor(random() * 9)].map((k) => k * u.step);
  if (form === "none") return { parts: [u.form(n)], upper: 0, lower: 0 };
  if (form === "±") return { parts: [u.form(n), `±${u.limit(a)}`], upper: a, lower: -a };
  if (form === "+-") return { parts: [u.form(n), `+${u.limit(a)} -${u.limit(b)}`], upper: a, lower: -b };
  if (form === "+/-") return { parts: [u.form(n), [`+${u.limit(a)}`, `-${u.limit(b)}`]], upper: a, lower: -b };
  return { parts: [[u.limit(n), u.limit(n - b)]], upper: 0, lower: -b };
}

const FORMS = ["none", "none", "±", "+-", "+/-", "limits", "limits"];
const NOTES = ["TYP", "H7", "NOTE 3", "BOTH SIDES", "AFTER PLATING", "FAR SIDE", "MAX", "SEE B", "(A)", "*", "REF", "2 SIDES", "±0.1 TYP", "1", "#3", "M6", "EQ SP", "4 HOLES", "MIN", "R2", "45°", "GRIND", "Ra 1.6", "STEEL PIN 3"];

// One callout: {rows: [[part]], truth: {value, upper, lower, count}, own: what the depth has to say}.
function callout(hole) {
  const u = UNITS[pick(["mm", "inch"])];
  const n = hole ? u.size : u.length;
  const main = tolerance(u, n, pick(FORMS));
  const count = random() < 0.35 ? pick([2, 3, 4, 6]) : 1;
  const behind = count > 1 && random() < 0.3;
  const rows = [[...main.parts]];
  const word = hole && random() < 0.2; // DIA behind the number, not Ø before it
  if (hole && !word) {
    if (typeof rows[0][0] === "string" && random() < 0.8) rows[0][0] = `Ø${rows[0][0]}`;
    else rows[0].unshift("Ø");
  }
  if (random() < 0.2) rows[0].push(u.sign.trim());
  if (word) rows[0].push("DIA");
  if (count > 1 && !behind) rows[0].unshift(`${count}X`);
  const next = (...parts) => (random() < 0.7 ? rows.at(-1).push(...parts) : rows.push(parts));
  let depth = null;
  if (hole && random() < 0.6) {
    depth = tolerance(u, u.deep(), pick(FORMS));
    const sign = pick(["↧", "X", "", "DEEP"]);
    depth.all = sign === "↧" ? ["↧", ...depth.parts] : [...(sign === "X" ? ["X"] : []), ...depth.parts, pick(["DEEP", "DP", "DEPTH", "DEEP MIN"])];
    next(...depth.all);
  } else if (hole && random() < 0.3) next("THRU");
  if (hole && random() < 0.3) {
    const wide = u.form(n * 1.5);
    next(...pick([
      [`⌴Ø${wide}`, `↧${u.form(u.deep() / 4)}`], [`⌵Ø${wide}`, "X 82°"], ["CBORE", wide, "X", u.form(u.deep() / 4), "DEEP"], [`CSK ${wide} X 82°`],
      [u.form(u.deep() * 1.5), "DEEP"], [`↧${u.form(u.deep() * 1.5)}`], [`Ø${wide}`], ["TAP", "M22 x 1.5"], ["SPOTFACE", `Ø${wide}`], ["C'BORE", `Ø${wide}`, "X", u.form(u.deep() / 4), "DEEP"], [`(${wide})`], [`${count + 1}X`, `Ø${wide}`, "THRU"],
    ]));
  }
  if (behind) next(pick([`${count}X`, `${count} PLACES`, `(${count}X)`]));
  const words = random() < 0.3 ? pick(NOTES) : null;
  if (words) next(words);
  const many = words === "4 HOLES" ? (count > 1 ? null : 4) : count; // null: not clear, so it has to ask
  return { u, rows, truth: { value: n, upper: main.upper, lower: main.lower, count: many }, main, depth };
}

// The parts of the rows as texts of the page, from (x, y) on.
function place(rows, x, y) {
  const out = [];
  const whole = random() < 0.4; // a row as one text, as far as nothing stands above each other
  for (const row of rows) {
    let at = x;
    let last = null;
    let step = 14;
    for (const part of row) {
      if (at > 740) { // the edge of the sheet
        y += step;
        [at, last, step] = [x, null, 14];
      }
      if (Array.isArray(part)) {
        step = 25;
        // The size stands between the two rows, or on one of them (#61).
        const [up, down] = /^[+-]/.test(part[0]) ? pick([[-5.5, 5.5], [0, 11], ...(row === rows[0] ? [[-11, 0]] : [])]) : [-5.5, 5.5];
        const both = part.map((t, i) => put(t, at, y + (i ? down : up)));
        if (!down) step = 14; // the next row follows the lowest one
        out.push(...both);
        at += Math.max(...both.map((t) => t.width)) + pick([1.5, 3, 5]);
        last = null;
      } else if (last && whole && last.at[0] + last.width < 700) {
        const made = put(`${last.text} ${part}`, last.at[0], y);
        Object.assign(last, made);
        at = last.at[0] + last.width + 3;
      } else {
        last = put(part, at, y);
        out.push(last);
        at += last.width + pick([1.5, 3, 5, 5, 9, 16]);
      }
    }
    y += step;
  }
  return out;
}

const bare = (s) => s.replace(/\s+/g, "").toUpperCase();
const near = (a, b) => Math.abs(a - b) < 1e-6;

// Does a row say this part? Each number and each word of it; DIA is said by Ø, and 4 HOLES by the count. A row can also say
// that there are more texts than it names.
const pieces = (part) => bare(part).match(/\d*[.,]?\d+|[A-Z]+|[^\s\w.,+±()/-]/g) ?? [];
const says = (row, part) => /MORETEXTSSTANDNEARIT/.test(row) || pieces(part).every((t) => row.includes(t) || (t === "DIA" && row.includes("Ø")) || ("⌴⌵".includes(t) && /COUNTER(?:BORE|SINK)/.test(row)));

function check(hole) {
  const made = callout(hole);
  const { u, rows, truth, main, depth } = made;
  const content = sheet("", [], hole ? H : L);
  const host = content.texts.pop();
  content.texts[0].text = u.title[0];
  content.texts[1].text = u.title[2];
  content.texts[2].text = u.title[1];
  content.texts.push(put("SCALE 1:1", 500, 575), ...place(rows, host.at[0], host.at[1]));
  const { result, work, offered, hints } = read(content);
  const name = `${hole ? "hole" : "length"}: ${rows.map((r) => r.map((p) => (Array.isArray(p) ? `{${p.join(" / ")}}` : p)).join(" ")).join(" | ")}`;
  const faults = [];
  const [x, y] = host.at;
  const mine = work.dimensions.map((d, i) => ({ d, s: result.sizes[i] })).filter(({ s }) => s.at[0] > x - 20 && Math.abs(s.at[1] - y) < 90 && (hole || s.at[1] > 280));
  // All that a person sees in the row of a size.
  const row = ({ d }) => bare([d.count > 1 ? `${d.count}X ${d.count} PLACES (${d.count}X) HOLES` : "", d.text, d.name, d.words, d.tolerance ? `${u.limit(d.tolerance.upper)} ${u.limit(-d.tolerance.lower)}` : "", ...hints.get(d.id) ?? []].join(" ~ "));
  const show = ({ d, s }) => `${offered.includes(d) ? "OFFERED " : ""}${d.count}x ${d.kind} ${d.text} ${d.tolerance ? JSON.stringify(d.tolerance) : ""} (${d.name}) words (${d.words ?? ""}) look ${s.look} ${JSON.stringify(hints.get(d.id))}`;
  const all = rows.flat(2).flatMap((p) => p.split(" ")).filter((p) => !/^(?:X|"|MM|Ø)$/i.test(p));
  for (const m of mine) {
    const { d, s } = m;
    if (offered.includes(d)) {
      // Another size of the same callout, such as a counterbore, is wrong only when it stands for the first one.
      if (near(d.value, truth.value) || mine.filter((o) => o.d.kind !== "note").length === 1) {
        if (!near(d.value, truth.value)) faults.push("value");
        if (!near(d.tolerance?.upper ?? 0, truth.upper) || !near(d.tolerance?.lower ?? 0, truth.lower)) faults.push("tolerance");
        if (d.count !== truth.count) faults.push("count");
        if (d.kind !== (hole ? "diameter" : "length")) faults.push("kind");
      }
    }
    // A note that asks for nothing says all of the depth, and nothing of the hole.
    if (d.kind === "note" && !s.look && d.about === "depth" && depth && depth.parts.flat().some((p) => says(row(m), p))) {
      if (!mine.some((o) => o.d.about === "depth" && depth.parts.flat().every((p) => says(row(o), p)))) faults.push("depth not whole");
      if (main.parts.flat().some((p) => /[+±-]|^[\d.]+$/.test(p) && says(row(m), p) && !says(bare(depth.parts.flat().join(" ")), p))) faults.push("depth with limits of the hole");
    }
  }
  const size = mine.some(({ d }) => d.value !== null && near(d.value, truth.value));
  // When the number of the callout is no size, its texts stand in the list "Not taken as sizes".
  const seen = [...mine.map(row), ...(size ? [] : result.others.map((o) => bare(o.text)))].join(" ~ ");
  const gone = all.filter((p) => !says(seen, p));
  if (gone.length) faults.push(mine.some(({ d }) => offered.includes(d)) ? "words gone, and offered" : "words gone");
  return { name, faults, gone, asks: !mine.some(({ d }) => offered.includes(d)), sizes: mine.map(show) };
}

// The cases of the issue, with the exact reading: limits and a tolerance before the depth are the hole's, behind it the
// depth's, with the sign for depth and with DEEP. [parts, tolerance of the hole, the depth, does the hole ask?]
const CASES = [
  [["Ø", ["20.05", "20.01"], "X 12 DEEP"], [0, -0.04], "X 12 DEEP", true],
  [["Ø", ["20.05", "20.01"], "↧12"], [0, -0.04], "↧12", true],
  [["Ø20", ["+0.05", "-0.02"], "X 12 DEEP"], [0.05, -0.02], "X 12 DEEP", false],
  [["Ø20", ["+0.05", "-0.02"], "↧12"], [0.05, -0.02], "↧12", false],
  [["⌴Ø20", ["+0.05", "-0.02"], "↧12"], [0.05, -0.02], "↧12", false],
  [["Ø20 ↧", ["12.05", "11.95"]], null, "↧12.05, 12.05 11.95", false],
  [["Ø20 ↧12", ["+0.05", "-0.02"]], null, "↧12, +0.05 -0.02", false],
  [["Ø20 X 12", ["+0.05", "-0.02"], "DEEP"], null, "X 12 DEEP, +0.05 -0.02", false],
];
function sizesOf(parts) {
  const content = sheet("", [], H);
  let [at, y] = content.texts.pop().at;
  for (const p of parts) {
    const both = [p].flat().map((t, i, all) => put(t, at, y + (all.length > 1 ? 11 * i - 5.5 : 0)));
    content.texts.push(...both);
    at += Math.max(...both.map((t) => t.width)) + 3;
  }
  return read(content).result.sizes.filter((s) => s.at[0] > 480);
}
if (!other && !only) {
  for (const [parts, limits, deep, asks] of CASES) {
    const sizes = sizesOf(parts);
    const [hole, depth] = ["diameter", "note"].map((kind) => sizes.find((s) => s.kind === kind));
    const got = hole?.tolerance && [hole.tolerance.upper, hole.tolerance.lower].map((v) => Number(v.toFixed(6)));
    assert.deepEqual([sizes.length, got, depth?.text, hole?.look, depth?.look], [2, limits, deep, asks, false], JSON.stringify(parts));
  }
  // A number is not cut in two to make a count: Ø25 X is not Ø2, five times.
  for (const t of ["Ø25 X", "Ø12.5 X", "Ø125 PLACES"]) for (const s of sizesOf([t])) assert.ok(s.count === 1 && ![1, 2, 12].includes(s.value), `${t}: ${s.count} x ${s.text}`);
}

const kinds = new Map();
const failed = [];
let asks = 0;
for (let i = 0; i < MANY; i += 1) {
  const got = check(i % 4 !== 0);
  if (got.asks) asks += 1;
  for (const f of new Set(got.faults)) kinds.set(f, (kinds.get(f) ?? 0) + 1);
  if (got.faults.length) failed.push(got);
}
console.log(`${MANY} callouts made of parts: ${failed.length} lose something without a word${kinds.size ? ` (${[...kinds].map(([k, n]) => `${k} ${n}`).join(", ")})` : ""}; ${asks} ask for a look`);
if (verbose) for (const f of failed) console.log(`${f.faults.join(", ")}${f.gone.length ? ` [${f.gone.join(" ")}]` : ""} | ${f.name}\n    ${f.sizes.join("\n    ")}`);
if (other) process.stdout.write(`${other}: ${spawnSync(process.execPath, [new URL(import.meta.url).pathname, other, "--count", ...process.argv.filter((a) => a.startsWith("--seed="))], { encoding: "utf8" }).stdout}`);
else if (!only) assert.equal(failed.length, 0, failed.slice(0, 10).map((f) => `${f.faults.join(", ")}: ${f.name}`).join("\n"));
