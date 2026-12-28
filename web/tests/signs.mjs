// Signs before a number that a program draws as many short strokes, once or twice (#39): a diameter must not become a
// length without a word. The small pages are made here, in points, y down. Original code.
// Usage: node web/tests/signs.mjs <built page>

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const { readPage } = await import(pathToFileURL(resolve(process.argv[2], "read.js")).href);
const EM = 10;
const text = (t, x, y) => ({ text: t, at: [x, y], along: [1, 0], width: 0.52 * EM * t.length, height: EM });
const arrow = ([x, y], u) => [[x, y], [x - 8 * u, y + 1.4], [x - 8 * u, y - 1.4]];
const level = (t, x0, x1, y, x) => ({
  lines: [[[x0, 20], [x0, y + 5]], [[x1, 20], [x1, y + 5]], [[x0 + 8, y], [x1 - 8, y]]], fills: [arrow([x0, y], -1), arrow([x1, y], 1)], texts: [text(t, x, y - 4)],
});
const both = (...parts) => Object.fromEntries(["lines", "arcs", "fills", "texts"].map((k) => [k, parts.flatMap((p) => p[k] ?? [])]));
const page = (...parts) => readPage({ pictures: 0, unseen: 0, comments: [], ...both(...parts) }, { width: 600, height: 400 });

// A round of `n` strokes around (x, y), without those that `open` leaves out.
const ring = (x, y, r, n, open = () => false) => Array.from({ length: n }, (_, i) => [i, i + 1].map((k) => [x + r * Math.cos((2 * Math.PI * k) / n), y + r * Math.sin((2 * Math.PI * k) / n)])).filter((_, i) => !open(i));
const slash = (x, y) => [[x - 2, y + 4.8], [x + 2, y - 4.8]];
// Of the number 100 over its line, with these lines before it: [kind, does it ask for a look, its words].
const read = (lines, arcs = []) => {
  const got = page(level("60", 300, 420, 100, 350), level("100", 50, 250, 100, 140), level("80", 50, 210, 160, 120), { lines, arcs });
  const s = got.sizes.find((o) => o.value === 100);
  return [s.kind, s.look, s.words, s.fits];
};
const [X, Y] = [133, 92.5]; // the middle of the sign

for (const n of [8, 12, 24, 40]) for (const times of [1, 2]) {
  const once = [...ring(X, Y, 3.1, n), slash(X, Y)];
  assert.deepEqual(read(Array(times).fill(once).flat()), ["diameter", false, null, true], `a Ø of ${n} strokes, drawn ${times} times`);
}
// Where the slash crosses the round, some programs leave it open.
const crossed = (i) => [6, 7, 26, 27].includes(i);
assert.deepEqual(read([...ring(X, Y, 3.1, 40, (i) => crossed((i + 26) % 40)), slash(X, Y)]), ["diameter", false, null, true], "a round that is open at its slash");
// A round of small arcs and strokes, as it comes out of one long path.
const arcs = [0, 1, 2].map((i) => ({ centre: [X, Y], radius: 3.1, from: 0.6 * i, sweep: 0.6, ends: [0.6 * i, 0.6 * (i + 1)].map((a) => [X + 3.1 * Math.cos(a), Y + 3.1 * Math.sin(a)]), dash: false }));
assert.deepEqual(read([...ring(X, Y, 3.1, 40, (i) => i < 11), slash(X, Y)], arcs), ["diameter", false, null, true], "a round of arcs and strokes");

// What is no whole round, or has no slash, is not taken for one, and never goes without a word.
const asks = (lines, what) => {
  const [kind, look] = read(lines);
  assert.deepEqual([kind, look], ["length", true], what);
};
asks([...ring(X, Y, 3.1, 40, (i) => i < 20), slash(X, Y), slash(X, Y)], "half a round with a slash");
asks(ring(X, Y, 3.1, 40), "a round without a slash");
asks([...ring(X, Y, 3.1, 80, (i) => i % 2 > 0), slash(X, Y)], "a round of dots with a slash");
asks([slash(X, Y), [[X - 2.6, Y + 4.8], [X + 1.4, Y - 4.8]]], "a slash and a copy a little beside it");
asks([slash(X, Y), slash(X, Y)], "a slash alone, twice");
const wave = Array.from({ length: 12 }, (_, i) => [[X - 4 + 0.6 * i, Y + (i % 2)], [X - 4 + 0.6 * (i + 1), Y + ((i + 1) % 2)]]);
asks([...wave, slash(X, Y), slash(X, Y)], "a slash among short strokes");
asks(wave, "short strokes alone");

// A countersink is still one, also drawn twice: its two lines lie apart at the top.
const sink = [[[X - 4, Y - 3.5], [X, Y + 3.5]], [[X, Y + 3.5], [X + 4, Y - 3.5]]];
for (const times of [1, 2]) assert.equal(read(Array(times).fill(sink).flat())[2], "countersink", `a countersink drawn ${times} times`);
// And the other signs of straight lines, drawn twice.
const square = [[[X - 3, Y - 3], [X + 3, Y - 3]], [[X + 3, Y - 3], [X + 3, Y + 3]], [[X + 3, Y + 3], [X - 3, Y + 3]], [[X - 3, Y + 3], [X - 3, Y - 3]]];
for (const times of [1, 2]) assert.equal(read(Array(times).fill(square).flat())[2], "square", `a square drawn ${times} times`);
// The outline of a filled arrow is no ±, also when it is drawn twice.
const head = [[[X - 3, Y - 0.1], [X + 3, Y - 0.7]], [[X + 3, Y - 0.7], [X + 3, Y + 0.7]], [[X + 3, Y + 0.7], [X - 3, Y - 0.1]]];
for (const times of [1, 2]) asks(Array(times).fill(head).flat(), `the outline of an arrow, drawn ${times} times`);
// A small round of strokes behind a number is a degree sign, however short its strokes are.
for (const times of [1, 2]) {
  const got = page({ texts: [text("45", 300, 200)], lines: Array(times).fill(ring(312.6, 193.5, 1.1, 40)).flat() });
  assert.deepEqual(got.sizes.map((s) => [s.kind, s.value]), [["angle", 45]], `a ° of strokes, drawn ${times} times`);
}

// A counterbore or a countersink before a Ø that stands apart from its number is found as before one that stands near (#126).
const bore = (x) => [[[x - 3, Y - 1], [x - 3, Y + 3.5]], [[x - 3, Y + 3.5], [x + 3, Y + 3.5]], [[x + 3, Y + 3.5], [x + 3, Y - 1]]];
const vee = (x) => sink.map((l) => l.map(([u, v]) => [u - X + x, v]));
for (const [what, drawn] of [["counterbore", bore], ["countersink", vee]]) for (const away of [0, 6, 9, 12, 14, 16]) for (const gap of [2, 3.5, 5]) {
  const x = X - away;
  const [kind, , words, fits] = read([...ring(x, Y, 3.1, 24), slash(x, Y), ...drawn(x - 3.1 - gap - 3)]);
  assert.deepEqual([kind, words, fits], ["diameter", what, true], `a ${what}, ${gap} before a Ø that stands ${away} farther away`);
}

// The letter n for a Ø is only where it can be no fit (#126), and no text is changed by it.
const plain = [level("60", 300, 420, 100, 350), level("80", 50, 210, 160, 120)];
const beside = (fit) => page(...plain, level("30", 50, 110, 220, 60), { texts: [text(fit, 80, 216), text("+0.028", 95, 211), text("+0.015", 95, 222)] });
const shown = (got, fit) => JSON.stringify(got.sizes.map((s) => [s.kind, s.value, s.tolerance, s.look, s.text, s.hints])).replaceAll(fit, "FIT");
assert.ok(!beside("n6").sizes.some((s) => s.kind === "diameter"), "n6 with its limits beside 30 is a fit");
assert.equal(shown(beside("n6"), "n6"), shown(beside("k6"), "k6"), "n6 with its limits is taken as k6 is");
// Both limits of a fit n are more than 0 (#197). In brackets they are its limits too, and with other limits the n is a Ø.
const one = (t, ...behind) => page(...plain, level("30", 50, 230, 220, 60), { texts: [text(t, 80, 216), ...behind] });
for (const more of [" (+0.028/+0.015)", "(+0.028 +0.015)", " ( +0.028 / +0.015 )", " TYP (+0.028/+0.015)", " [+0.028/+0.015]", " +0.028/+0.015"]) {
  assert.ok(!one(`n6${more}`).sizes.some((s) => s.kind === "diameter"), `n6${more} beside 30 is a fit`);
  assert.equal(shown(one(`n6${more}`), "n6"), shown(one(`k6${more}`), "k6"), `n6${more} is taken as k6 is`);
}
const round = (got, what) => {
  const s = got.sizes.find((o) => o.value === 20);
  assert.deepEqual([s?.kind, s?.look], ["diameter", true], what);
  assert.ok(s.hints.some((h) => h.startsWith("No circle shows that the letter n")), s.hints.join(" "));
  return [s.tolerance.upper, s.tolerance.lower];
};
for (const [limits, upper, lower] of [["±0.1", 0.1, -0.1], ["+0.1/-0.2", 0.1, -0.2], ["+0.1 0", 0.1, 0], ["0/-0.1", 0, -0.1]]) assert.deepEqual(round(one(`n20 ${limits}`), `n20 ${limits} beside 30`), [upper, lower]);
for (const [up, low] of [["+0.1", "-0.1"], ["+0.1", "0"]]) assert.deepEqual(round(one("n20", text(up, 100, 211), text(low, 100, 222)), `n20 with ${up} over ${low} beside 30`), [0.1, Number(low)]);
const alone = page(...plain, { texts: [text("n7", 300, 300)] }).sizes.find((s) => s.value === 7);
assert.deepEqual([alone.kind, alone.look], ["diameter", true]);
assert.ok(alone.hints.some((h) => h.includes("before this number: n7.")), alone.hints.join(" "));
// A number that is only a fraction in one letter has its Ø as any other: as a text of its own, or drawn (#197).
const sized = (parts, value) => {
  const s = page(...plain, parts).sizes.find((o) => o.value === value);
  return [s?.kind, s?.count];
};
for (const [number, value] of [["½", 0.5], ["1/2", 0.5], ["2½", 2.5], ["⅜ THRU", 0.375]]) {
  for (const [sign, count] of [["Ø", 1], ["4X Ø", 4]]) assert.deepEqual(sized({ texts: [text(sign, 300, 300), text(number, 300 + 5.2 * sign.length + 12, 300)] }, value), ["diameter", count], `${sign}, a gap, ${number}`);
  for (const away of [0, 6, 14]) assert.equal(sized({ texts: [text(number, 300, 300)], lines: [...ring(293 - away, 296.5, 3.1, 24), slash(293 - away, 296.5)] }, value)[0], "diameter", `a drawn Ø, ${away} farther away, and ${number}`);
}
console.log("The signs that are drawn as strokes: all as they should be.");
