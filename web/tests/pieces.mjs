// Limits that a file writes in pieces, in any order (#94): the digits before their signs, or the size and a sign in one text. They
// are read as when they are written in order. And a depth with a dimension line of its own, as in a section, which is the length
// of that line, while a depth in the callout of a hole stays its note. The pages are made up (sheet.mjs). Original code, no packages.
// Usage: node web/tests/pieces.mjs <built page>

import assert from "node:assert/strict";
import { H, K, L, dimension, put, read, sheet } from "./sheet.mjs";

let count = 0;
const wrong = [];
const check = (name, body) => {
  count += 1;
  try {
    body();
  } catch (e) {
    wrong.push(`${name}: ${e.message}`);
  }
};
const wide = (t, size = 10) => put(t, 0, 0, size).width;
const tol = (s) => s.tolerance && [s.tolerance.upper, s.tolerance.lower];
// Each limit as its sign and its digits, above each other right of the size. `order`: how the four pieces come out of the file.
const ORDERS = new Map([["in order", [0, 1, 2, 3]], ["digits first", [1, 3, 2, 0]], ["lower first", [2, 3, 0, 1]], ["signs last", [3, 1, 0, 2]]]);
const limits = (number, order, [up, low] = ["0.02", "0.01"]) => {
  const x = wide(number) + 3;
  const all = [["+", x, -11], [up, x + wide("+") + 0.6, -11], ["-", x, 0], [low, x + wide("+") + 0.6, 0]];
  return ORDERS.get(order).map((i) => all[i]);
};
for (const order of ORDERS.keys()) {
  check(`a length, ${order}`, () => {
    const s = read(sheet("60", limits("60", order), L)).result.sizes.filter((o) => o.kind === "length" && !["120", "70"].includes(o.text));
    assert.deepEqual(s.map((o) => [o.value, tol(o), o.look, o.fits]), [[60, [0.02, -0.01], false, true]]);
  });
  check(`a hole, ${order}`, () => {
    const s = read(sheet("Ø20", limits("Ø20", order), H)).result.sizes.filter((o) => o.kind === "diameter");
    assert.deepEqual(s.map((o) => [o.value, tol(o), o.look, o.fits]), [[20, [0.02, -0.01], false, true]]);
  });
  // Two sizes near each other are still not mixed up: each has its own limits, or a mark.
  check(`two sizes below each other, ${order}`, () => {
    const c = sheet("60", limits("60", order), L);
    dimension(c, [100, 325], [100 + 50 * K, 325]);
    c.texts.push(put("50", 170, 322), ...limits("50", order, ["0.05", "0.03"]).map(([t, x, y]) => put(t, 170 + x, 322 + y)));
    const got = read(c);
    for (const [value, own] of [[60, "[0.02,-0.01]"], [50, "[0.05,-0.03]"]]) {
      const s = got.result.sizes.find((o) => o.value === value);
      assert.ok(s && (s.look || JSON.stringify(tol(s)) === own), `${value}: ${JSON.stringify(s)}`);
    }
  });
}

// A depth beside the two arrows of a line of its own: 12 deep, seen from the side.
const SAID = /dimension line of its own/;
const side = (text, long = 12) => {
  const c = sheet("60", [], L);
  dimension(c, [600, 300], [600, 300 + long * K]);
  c.texts.push(put(text, 606, 300 + (long * K) / 2 + 3.5));
  return read(c).result.sizes;
};
const isNote = (c) => {
  const all = read(c).result.sizes;
  assert.ok(all.some((s) => s.kind === "note" && s.about === "depth") && !all.some((s) => s.kind === "length" && s.value === 12), JSON.stringify(all));
};
check("a depth at its own line", () => {
  const s = side("↧12").find((o) => o.value === 12);
  assert.deepEqual([s?.kind, s?.fits, s?.hints.some((h) => SAID.test(h))], ["length", true, true]);
});
check("with a tolerance", () => {
  const s = side("↧12 ±0.1").find((o) => o.value === 12);
  assert.deepEqual([s?.kind, s && tol(s)], ["length", [0.1, -0.1]]);
});
check("one that does not fit its line has a mark", () => {
  const all = side("↧12", 20).filter((s) => s.kind === "length" && s.value === 12);
  assert.ok(all.every((s) => s.look && s.fits === false), JSON.stringify(all));
});
check("right behind the size of a hole it stays a note", () => isNote(sheet("Ø20", [["↧12", 24, 0]], H)));
check("below the size of a hole it stays a note, also beside a line without a number", () => {
  const c = sheet("Ø20", [["↧12", 0, 12]], H);
  dimension(c, [497, 205], [497, 205 + 12 * K]);
  isNote(c);
});
check("without a line it stays a note", () => isNote(sheet("60", [], { more: [put("↧12", 606, 300)] })));

assert.deepEqual(wrong, []);
console.log(`limits in pieces, and depths at a line of their own: ok, ${count} cases`);
