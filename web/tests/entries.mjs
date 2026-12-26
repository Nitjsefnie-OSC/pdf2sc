// No text is cut into another number without the person seeing it (#2): a table of entries with what each
// one means, and thousands of made-up ones where every number that is typed must come out whole, or the
// entry is refused. Usage: node web/tests/entries.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const { parseTolerance, parseValue, showTolerance } = await import(pathToFileURL(resolve(process.argv[2], "values.js")));
const faults = [];
const near = (a, b) => Math.abs(a - b) <= 1e-9 * Math.max(1, Math.abs(b));
let count = 0;

// null: refused. [upper, lower], or a number.
const tolerances = {
  "+0.1": null, "-0.05": null, "-0.2": null, "+0,1": null, "+1/16": null, "+12": null, "-12": null, "+.005": null, "+1 1/16": null, "−0.1": null, "+0": null,
  "+1.250": null, "+1,250": null, "+1,250 0": null, "+10.05": null, "+0.10.05": null, "0.1 0.05": null, "+0.1 0.05": null, "0.1/0.05": null, "+0.1,-0.05": null, "+0,1,-0,05": null,
  "±0.1 -0.2": null, "±": null, "+": null, "+ -": null, "1e-3": null, "±1e-3": null, "+0.1e1 -0": null, "+0.1 -0.05 -0.02": null, "+-": null, "++0.1": null, "+0.1 --0.05": null, "H7": null, "±0.1mm": null,
  "+1-1/16": null, "+1 - 1/16": null, "1-1/16": null, "±1-1/16": null, "+0.1 - 0 .05": null, "+0. 1 -0": null, "+1/0 -1/0": null, "±630/620": null, "+3/ 0": [3, 0], "±99999999": null, "±0.00000001": null,
  "": "none", "±0.1": [0.1, -0.1], "0.1": [0.1, -0.1], "+/-0.1": [0.1, -0.1], "+/- .1": [0.1, -0.1], "+-0,1": [0.1, -0.1], "± 1/64": [1 / 64, -1 / 64], "±1 1/16": [1.0625, -1.0625], "±12": [12, -12],
  "+0.1 -0.05": [0.1, -0.05], "+0.1-0.05": [0.1, -0.05], "+0.1/-0.05": [0.1, -0.05], "+0.1 / -0.05": [0.1, -0.05], "-0.05/+0.1": [0.1, -0.05], "+ 0.1 - 0.05": [0.1, -0.05], "+0,1 -0,05": [0.1, -0.05], "+.005 -.002": [0.005, -0.002],
  "+0.2 +0.1": [0.2, 0.1], "-0.1 -0.2": [-0.1, -0.2], "+0.1 0": [0.1, 0], "0 -0.1": [0, -0.1], "0/-0.1": [0, -0.1], "+.005 .000": [0.005, 0], "+.005 -.000": [0.005, 0], "+12 -10": [12, -10], "+0.1 –0.2": [0.1, -0.2],
  "+1/16 -1/32": [1 / 16, -1 / 32], "+1/16-1/32": [1 / 16, -1 / 32], "+1 -1/16": [1, -1 / 16], "+1 1/16 -1/32": [1.0625, -1 / 32], "0 -1/16": [0, -1 / 16],
};
for (const [text, right] of Object.entries(tolerances)) {
  count += 1;
  const { tolerance: t, error } = parseTolerance(text);
  const read = error ? null : t && [t.upper, t.lower];
  const ok = right === null ? read === null && error.length > 20 : right === "none" ? !error && t === null : read && near(read[0], right[0]) && near(read[1], right[1]);
  if (!ok) faults.push(`tolerance "${text}" is read as ${JSON.stringify(read)}, not ${JSON.stringify(right)}`);
}

const values = {
  length: {
    40: 40, "40.": 40, "1.250": 1.25, "1,25": 1.25, "0,125": 0.125, ",5": 0.5, "007": 7, "3 7/16": 3.4375, "3–7/16": 3.4375, "3\u00a07/16": 3.4375, "7⁄16": 0.4375, "130/128": 130 / 128, "1/3": 1 / 3, "12.5mm": 12.5,
    "1,250": null, "0,125,000": null, "1,250,000": null, "1.250,5": null, "1 250": null, "-5": null, "+40": null, "±40": null, "1e3": null, "1E3": null, "0x10": null, "4X 9": null, "4X9": null, "4×9": null, "4 x Ø9": null, "2x 1/2": null, "40 ±0.1": null, "40±0.1": null, "40+0.1": null,
    ".630/.620": null, ".630-.620": null, "0.630 / 0.620": null, "630/620": null, "120/119": null, "16.05/16.00": null, "3½": null, "½": null, "3 1/2/4": null, "3.5 7/16": null, "3 7 16": null, "1/2-13": null, "0 7/16": null, "3 7/": null, "/16": null, "5'": null, "5' 3": null, "5'-3": null, "12 mm 5": null,
    "40 mm mm": null, "40 cm": null, "40 m": null, "4O": null, "l2": null, "(40)": null, "40*": null, "~40": null, "40 REF": null, "R5": null, "Ø9": null, "٤٠": null, "４０": null, "Infinity": null, "NaN": null, "1.2.3": null, "1..2": null, ".": null, ",": null, "1_000": null,
  },
  diameter: { "Ø9": 9, "ø 9": 9, "⌀9": 9, "9 DIA": 9, "DIA 9": 9, "DIA. 9": 9, "DIA .5": 0.5, "D9": 9, "Ø.5": 0.5, "Ø 3/8": 0.375, "Ø9 mm": 9, "DIA.5": null, "dia.500": null, "4X Ø9": null, "4 x 9": null, "Ø.630/.620": null, "Ø9H7": null, "ØØ9": null, "Ø": null, "R9": null, "M8": null, "9 D": null, "#7": null },
  radius: { R5: 5, "r 5": 5, "5R": 5, "5 RAD": 5, "5 rad.": 5, "R.5": 0.5, "R 1/16": 0.0625, "2X R5": null, RR5: null, R: null, "R5 TYP": null, "R5-6": null, "Ø5": null },
  angle: {
    45: 45, "45°": 45, "45º": 45, "7,5°": 7.5, ".5°": 0.5, "45 deg": 45, "45deg.": 45, "45° 30'": 45.5, "45°30’": 45.5, "45 30'": 45.5, "45deg30'": 45.5, "45° 30.5'": 45 + 30.5 / 60, "0° 30'": 0.5, "10° 0' 36\"": 10.01, "10° 36''": 10.01, "10°0′36″": 10.01, "0° 0' 45\"": 45 / 3600,
    "30'": null, "45'": null, "5'": null, '45"': null, "45''": null, "30' 15\"": null, "45'30\"": null, "7.5'": null, "45° 30": null, "45 30": null, "4530'": null, "45.5° 30'": null, "45° 30.5' 10\"": null, "45° 75'": null, "45° 30' 75\"": null, "45° -30'": null, "-45": null, "±45": null, "45°/46°": null, "45° ±1": null, "2X 45°": null, "1 x 45°": null, "361": null, "45 rad": null, "1e1": null, "45° 30' 15' ": null,
  },
};
for (const [kind, table] of Object.entries(values)) {
  for (const [text, right] of Object.entries(table)) {
    count += 1;
    const { value, error } = parseValue(text, kind, "mm");
    if (right === null ? !(error?.length > 15) : !near(value ?? NaN, right)) faults.push(`${kind} "${text}" is read as ${value}, not ${right}`);
  }
}

// What a person sees in the form again is what was read: nothing is rounded on the way.
for (const text of ["±1/64", "±1/128", "+0.00005 -0.00002", "±0.123456", "+1/3 0", "±10", "+100 -20", "0 -0.05", "0"]) {
  count += 1;
  const { tolerance: t } = parseTolerance(text);
  const { tolerance: again } = parseTolerance(showTolerance(t));
  if (!again || !near(again.upper, t.upper) || !near(again.lower, t.lower) || (t.upper && again.upper === 0)) faults.push(`tolerance "${text}" is shown as ${showTolerance(t)}`);
}

// Made up: each number in the text, taken as long as it goes, must be one of the numbers that come out.
// In a value 3-7/16 is one number; in a tolerance a minus always begins the next one.
const NUMBER = /\d+[ -]+\d+ ?\/ ?\d+|\d+ ?\/ ?\d+|[\d.,]*\d[\d.,]*/g;
const LIMIT = /\d+ +\d+ ?\/ ?\d+|\d+ ?\/ ?\d+|[\d.,]*\d[\d.,]*/g;
const meaning = (s) => {
  const f = s.match(/^(?:(\d+)[ -]+)?(\d+) ?\/ ?(\d+)$/);
  return f ? Number(f[1] ?? 0) + Number(f[2]) / Number(f[3]) : Number(s.replace(",", "."));
};
const typed = (s, number = NUMBER) => (s.match(number) ?? []).map(meaning).filter(Boolean).sort((a, b) => a - b);
const same = (a, b) => a.length === b.length && a.every((n, i) => near(n, b[i]));
const numbers = ["0.1", "0,1", ".05", "12", "1/16", "1 1/16", "3-7/16", "0", "0.10", "1,250", "30", ".630", "100"];
let accepted = 0;
const one = (text) => {
  count += 1;
  const { tolerance: t } = parseTolerance(text);
  if (!t) return;
  accepted += 1;
  const both = [t.upper, t.lower].map(Math.abs).filter(Boolean).sort((a, b) => a - b);
  const all = typed(text, LIMIT);
  const came = both.length === 2 && near(...both) && all.length === 1 ? [both[0]] : both; // ±
  const signs = t.lower >= 0 || /-/.test(text) || (/^[±\d.,]/.test(text) && all.length === 1);
  if (!same(came, all) || !signs) faults.push(`tolerance "${text}" is read as ${t.upper} / ${t.lower}`);
};
for (const a of numbers) {
  for (const s of ["", "+", "-", "±", "+ ", "- ", "+/-"]) {
    one(s + a);
    for (const between of ["", " ", "/", " / ", ";", ",", ", ", "  "]) {
      for (const s2 of ["", "+", "-", "- "]) for (const b of numbers) one(s + a + between + s2 + b);
    }
  }
}
for (const kind of ["length", "diameter", "radius", "angle"]) {
  for (const before of ["", "-", "+", "±", "R", "R ", "Ø", "Ø ", "DIA.", "DIA ", "4X ", "4x", "2 x Ø", "("]) {
    for (const a of numbers) {
      for (const after of ["", " mm", "mm", "°", "'", '"', " R", " DIA", "e3", "/.620", "-.620", " 5", " ±0.1", "° 30'", "' 30\"", "H7", ".", " 1/2"]) {
        const text = before + a + after;
        count += 1;
        const { value } = parseValue(text, kind, "mm");
        if (value === undefined) continue;
        accepted += 1;
        const parts = kind === "angle" && after === "° 30'" ? [value - 0.5, 30].sort((x, y) => x - y) : [value];
        if (!same(parts.filter(Boolean), typed(text.replace("DIA..", ".")))) faults.push(`${kind} "${text}" is read as ${value}`);
        if (after && !["", " mm", "mm", "°", " R", " DIA", ".", " 1/2", "° 30'"].includes(after)) faults.push(`${kind} "${text}": "${after}" is left out`);
      }
    }
  }
}
assert.ok(accepted > 300, `only ${accepted} are read: the test would not see a fault`);
assert.deepEqual(faults.slice(0, 40), [], `${faults.length} faults`);
// A refusal says how to write it.
assert.match(parseTolerance("+0.1").error ?? "", /only one limit.*\+0\.1 0.*±0\.1/, "one signed number says how to write it");
assert.match(parseTolerance("-0.05").error ?? "", /0 -0\.05/);
assert.match(parseValue("4X Ø9", "diameter", "mm").error, /behind 4X, and 4 under "How many times"/);
assert.match(parseValue(".630/.620", "length", "inch").error, /two limits/);
assert.match(parseValue("30'", "angle", null).error ?? "", /0° 30'/);
console.log(`${count} entries: ${accepted} of the made-up ones read right, the rest refused: ok`);
