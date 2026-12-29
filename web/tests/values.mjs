// Tests of the page's numbers without a browser (#2): what a person types, what the marks measure, when
// the two do not agree. Usage: node web/tests/values.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const from = (name) => import(pathToFileURL(resolve(process.argv[2], name)));
const { parseValue, parseTolerance, showTolerance, showValue } = await from("values.js");
const g = await from("geometry.js");
const { agrees, compare, flags, measure } = await from("judge.js");
const near = (a, b, by = 1e-9) => assert.ok(Math.abs(a - b) <= by, `${a} is not ${b}`);

const right = [
  ["40", 40], [" 1.375 ", 1.375], [".5", 0.5], ["12,5", 12.5], ["0,125", 0.125], ["1,25", 1.25], ["3 7/16", 3.4375], ["3-7/16", 3.4375],
  ["3 - 7/16", 3.4375], ["7/16", 0.4375], ["15/8", 1.875], ["120 mm", 120],
  ["Ø 9", 9, "diameter"], ["⌀9", 9, "diameter"], ["9 DIA.", 9, "diameter"], ["R8", 8, "radius"], ["8 R", 8, "radius"], ["R 8 mm", 8, "radius"],
  ["45", 45, "angle"], ["45°", 45, "angle"], ["7,5 deg", 7.5, "angle"], ["45° 30'", 45.5, "angle"], ["10° 0' 36\"", 10.01, "angle"], ["360", 360, "angle"],
];
for (const [text, value, kind = "length"] of right) near(parseValue(text, kind, "mm").value, value);
near(parseValue('3 7/16"', "length", "inch").value, 3.4375);
near(parseValue("2 in.", "length", "inch").value, 2);

// What can mean two things, or nothing, is asked, never guessed.
const wrong = [
  ["", /Type the value/], ["1,250", /1\.250 or 1250/], ["12,500", /two numbers/], ["3 7/0", /0 below/], ["3 16/7", /one or more/], ["0", /more than 0/], ["-5", /Type a number/],
  ["1e3", /Type a number/], ["12 5", /Type a number/], ["3O", /Type a number/], ["1.2.3", /Type a number/], ["9999999", /too large/], ["R8", /Type a number/], ['2"', /says inch, but the drawing is set to mm/],
  ["361", /too large/, "angle"], ["45° 75'", /below 60/, "angle"], ["<b>", /Type the angle/, "angle"], ["1".repeat(400), /too large/],
];
for (const [text, message, kind = "length"] of wrong) assert.match(parseValue(text, kind, "mm").error ?? "", message, text);

// The unit of the drawing may stand behind a tolerance; another one is refused with the reason (#10).
for (const [text, unit, want] of [["±0.5°", "degree", 0.5], ["±0.1 mm", "mm", 0.1], ["±0.1mm", "mm", 0.1], ['±.005"', "inch", 0.005]]) {
  const { tolerance, error } = parseTolerance(text, unit);
  assert.equal(error, undefined, `${text}: ${error}`);
  near(tolerance.upper, want);
  near(tolerance.lower, -want);
}
for (const [text, unit] of [["±0.1 mm", "inch"], ["±0.5°", "mm"], ["±0.1 mm", "degree"]]) assert.ok(parseTolerance(text, unit).error?.length > 15, `${text} is no tolerance in ${unit}`);

// Title block and lengths together (#6): only when both say the same, no question is asked.
const { weigh } = await from("read.js");
const said = { of: 2, to: 1 }; // 2:1
const true1 = 25.4 / 72 / 2;
assert.equal(weigh(said, "mm", { perPoint: true1 }).state, "agree");
assert.equal(weigh(said, "mm", { perPoint: true1 * 1.03 }).state, "differ");
assert.equal(weigh(said, "inch", { perPoint: true1 }).state, "differ");
assert.deepEqual([weigh(said, null, { perPoint: true1 }).state, weigh(said, null, { perPoint: true1 }).unit], ["unit", "mm"]);
assert.equal(weigh(said, null, { perPoint: 7 }).state, "differ");
assert.equal(weigh(null, "mm", { perPoint: 7 }).state, "lines");
assert.equal(weigh(said, "mm", null).state, "words");
assert.equal(weigh(null, "mm", null).state, "none");

const limits = [
  ["", null], ["±0.1", [0.1, -0.1]], ["0.1", [0.1, -0.1]], ["+/- 0.1", [0.1, -0.1]], ["+-0,1", [0.1, -0.1]], ["+0.1 -0.05", [0.1, -0.05]], ["+0.1/-0.05", [0.1, -0.05]],
  ["-0.05 +0.1", [0.1, -0.05]], ["+0.2 +0.1", [0.2, 0.1]], ["+0.1 0", [0.1, 0]], ["± 1/64", [1 / 64, -1 / 64]], ["+0.1 −0.2", [0.1, -0.2]],
];
for (const [text, both] of limits) {
  const { tolerance, error } = parseTolerance(text);
  assert.equal(error, undefined, `${text}: ${error}`);
  assert.deepEqual(tolerance && [tolerance.upper, tolerance.lower], both, text);
  assert.deepEqual(parseTolerance(showTolerance(tolerance)).tolerance?.lower.toFixed(4), tolerance?.lower.toFixed(4), `${text} shown and read again`);
}
for (const text of ["x", "H7", "0.1 0.2 0.3", "±"]) assert.match(parseTolerance(text).error, /Type the tolerance/, text);

// Turning the page never moves a mark on it.
for (const turn of [0, 1.2, 90, -90, 180, 33.33]) {
  const m = g.viewMatrix(turn, 2.5, [421, 297], [300, 200]);
  near(g.distance(g.apply(m, [421, 297]), [300, 200]), 0, 1e-9);
  near(g.distance(g.apply(g.invert(m), g.apply(m, [17, 580])), [17, 580]), 0, 1e-9);
}
assert.deepEqual(g.apply(g.viewMatrix(90, 1, [0, 0], [0, 0]), [10, 0]).map(Math.round), [0, 10], "90 degrees are clockwise");
for (const [d, tidy] of [[190, -170], [-180, 180], [360, 0], [-1.234, -1.23], [540, 180], [179.999, 180]]) assert.equal(g.tidyTurn(d) + 0, tidy);
near(g.straighten([0, 0], [100, 2], 0), -1.15);
near(g.straighten([100, 2], [0, 0], 0), -1.15, 1e-9); // the same line from its other end
near(g.straighten([0, 0], [2, 100], 0), 1.15);
near(g.straighten([0, 0], [100, 2], 90), 88.85);
const c = g.circle([10, 0], [0, 10], [-10, 0]);
near(c.radius, 10);
near(g.distance(c.centre, [0, 0]), 0);
assert.equal(g.circle([0, 0], [5, 0.01], [10, 0]), null, "three points on a line are no circle");
near(g.angle([0, 0], [10, 0], [0, 10]), 90);
near(g.angle([0, 0], [10, 0], [-10, 0.0001]), 180, 0.01);

// 1 mm is 3 points on this page; its longer side is 842, so a hand is 1.7 points or 0.56 mm.
const drawing = { unit: "mm", page: { width: 842, height: 595 }, scale: { from: [0, 0], to: [300, 0], distance: 100 } };
const d = (kind, points, value, more) => ({
  kind, points, value, text: value === null ? null : String(value), unit: kind === "angle" ? "degree" : "mm", count: 1, doubtful: false, confirmed: true, corrected_from: null, read_by: { who: "person", name: null }, ...more,
});
near(measure(d("length", [[0, 0], [0, 120]], 40), drawing), 40);
near(measure(d("diameter", [[30, 0], [0, 30], [-30, 0]], 20), drawing), 20);
near(measure(d("radius", [[30, 0], [0, 30], [-30, 0]], 10), drawing), 10);
assert.equal(measure(d("length", [[0, 0], [0, 120]], 40), { ...drawing, scale: null }), null);
const line = (value) => d("length", [[0, 0], [0, 120]], value);
assert.equal(agrees(line(40.5), drawing), true);
assert.equal(agrees(line(41), drawing), false);
assert.equal(agrees(line(null), drawing), null);
const long = (value) => d("length", [[0, 0], [600, 0]], value); // 200 mm: two percent count
assert.equal(agrees(long(203.9), drawing), true);
assert.equal(agrees(long(205), drawing), false);
const corner = (value) => d("angle", [[0, 0], [300, 0], [0, 300]], value);
assert.deepEqual([90, 91, 92, 270].map((v) => agrees(corner(v), drawing)), [true, true, false, true]);
const names = (x) => flags(x, drawing).map((f) => f.flag);
assert.deepEqual(names(line(40)), []);
assert.deepEqual(names(line(null)), ["missing"]);
assert.deepEqual(names(line(48)), ["differs"]);
assert.deepEqual(names({ ...line(40), doubtful: true, confirmed: false, corrected_from: { text: "48", value: 48 } }), ["doubtful", "unconfirmed", "corrected"]);
assert.deepEqual(names({ ...line(40), text: "4" }), ["differs"], "a file whose text and value are not the same number");
assert.match(compare(line(48), drawing).text, /measure 40 mm\. That does not fit 48\./);
assert.match(compare(line(40), { ...drawing, scale: null }).text, /scale is not set/);
// 2.55 beside 2.500 can be the slip of a hand or a wrong number: the page does not say that it fits (#148).
const typed = (points, text, on = drawing) => compare({ ...d("length", points, Number(text)), text }, on);
const small = [[0, 0], [0, 7.65]]; // 2.55 mm
assert.equal(agrees(d("length", small, 2.5), drawing), true, "still no flag");
const near255 = typed(small, "2.500");
assert.match(near255.text, /measure 2\.55 mm\. That is near 2\.5 mm, but not the same: compare the number/);
assert.ok(!near255.good && !near255.bad);
for (const text of ["2.55", "2.6", "2.560"]) assert.match(typed(small, text).text, /That fits\.$/, text);
assert.match(typed([[0, 0], [0, 120.9]], "40").text, /That fits\.$/, "40 is 39.5 to 40.5");
assert.match(typed([[0, 0], [0, 120.9]], "40.0").text, /That is near 40 mm/);
assert.match(compare({ ...d("length", small, 2.5), text: "2 1/2" }, drawing).text, /That is near 2\.5 mm/, "a fraction is exact");
assert.match(compare({ ...d("length", small, 2.5), text: "2,500" }, drawing).text, /That is near 2\.5 mm/);
assert.equal(showValue({ ...d("diameter", [], 9), text: "9" }), "Ø9 mm");
assert.equal(showValue({ ...d("length", [], 3.4375), text: "3 7/16", unit: "inch" }), "3 7/16 (3.4375 inch)");

// The unit of the drawing is changed after 120 mm was typed: the text and the value do not fit any more.
const changed = { ...line(40), text: "40 mm", unit: "inch" };
assert.deepEqual(names({ ...line(40), text: "40 mm" }), []);
assert.match(flags(changed, { ...drawing, scale: null }).map((f) => f.text).join(), /the text says 40 mm, the value is 40 inch/);
assert.equal(showValue(changed), "40 mm (40 inch)");
const { scaleProblem } = await from("judge.js");
assert.equal(scaleProblem({ unit: "mm", scale: { ...drawing.scale, text: "100 mm" } }), null);
assert.match(scaleProblem({ unit: "inch", scale: { ...drawing.scale, text: "100 mm" } }), /its text says 100 mm, the value is 100 inch/);

// The label of a mark that is seen at the edge of the screen stays on the screen.
const { drawMarks } = await from("paint.js");
const nothing = () => {};
const context = new Proxy({ measureText: (t) => ({ width: t.length * 8 }) }, { get: (o, k) => o[k] ?? nothing, set: () => true });
const edge = { drawing, dimensions: [{ ...d("length", [[4, 100], [4, 300]], 66.7), id: "d1" }, { ...d("length", [[-900, 100], [-900, 300]], 66.7), id: "d2" }] };
const labels = drawMarks(context, [1, 0, 0, 1, 0, 0], edge, { chosen: "d1", room: [390, 350] });
const { x, w } = labels.get("d1");
assert.ok(x - w / 2 >= 0, `the label begins at ${x - w / 2}`);
assert.ok(labels.get("d2").x < -800, "a mark that is not on the screen has no label there");

// What is offered for a measure (#32): a number of the drawing first, then a whole one, and none when nothing is near.
const { offerFor } = await from("offer.js");
const slope = (degrees) => ({ kind: "angle", points: [[0, 0], [300, 0], [300 * Math.cos((degrees * Math.PI) / 180), 300 * Math.sin((degrees * Math.PI) / 180)]] });
const offered = (x, reading = null, on = drawing) => offerFor(x, on, reading)?.text ?? null;
assert.equal(offered(slope(143.64)), "144");
assert.equal(offered(slope(143.5)), null, "half a degree is near no whole number");
assert.equal(offered({ kind: "length", points: [[0, 0], [0, 120.6]] }), "40");
assert.equal(offered({ kind: "length", points: [[0, 0], [0, 120]] }, null, { ...drawing, scale: null }), null);
assert.equal(offered({ kind: "note", points: [[0, 0]] }), null);
assert.equal(offered({ kind: "length", points: [] }), null);
const readAs = (kind, text, value, at = [0, 0]) => ({ kind, text, value, at });
const sizes = (...list) => ({ sizes: list, others: [] });
assert.equal(offered(slope(143.64), sizes(readAs("angle", "143.5°", 143.5), readAs("length", "143.7", 143.7))), "143.5°");
assert.equal(offered(slope(143.64), sizes(readAs("angle", "12°", 12))), "144", "what is far off is not offered");
assert.equal(offered(slope(143.64), sizes(readAs("angle", "143°", 143, [800, 500]), readAs("angle", "144.5°", 144.5, [90, 60]))), "144.5°", "the one beside the marks");
const box = [[0, 0], [9, 0], [9, 9], [0, 9]];
assert.equal(offered(slope(143.64), { sizes: [], others: [{ why: "note", text: "143.7°", box }] }), "143.7°");
assert.equal(offered(slope(143.64), { sizes: [], others: [{ why: "title", text: "143.7", box }] }), "144", "a number of the title block is no size");
console.log("values and measures: ok");
