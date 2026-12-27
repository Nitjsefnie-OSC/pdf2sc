// Random pages for the reader (#17, #23): crowded rows of sizes with and without limits, and chains of narrow and wide
// places whose numbers are right, changed, copied or missing. It counts what is right, what is wrong without a mark, and
// which line without a number is not told. With a second page it reads the same pages with both, for a table before and
// after. The pages come from a fixed row of numbers; points, y down. Original code, no packages.
// Usage: node web/tests/random.mjs <built page> [<built page to compare with>] [<pages of each kind>] [-v: each fault] [only=<part of a kind's name>]

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const list = process.argv.includes("-v");
const only = process.argv.find((a) => a.startsWith("only="))?.slice(5) ?? "";
const args = process.argv.slice(2).filter((a) => a !== "-v" && !a.startsWith("only="));
const PAGES = /^\d+$/.test(args.at(-1)) ? Number(args.pop()) : 300;
const readers = await Promise.all(args.map(async (dir) => (await import(pathToFileURL(resolve(dir, "read.js")).href)).readPage));
const [W, H] = [600, 400];

let seed = 17_023;
const chance = () => (seed = (seed * 48_271) % 2_147_483_647) / 2_147_483_647;
const from = (a, b) => a + (b - a) * chance();
const pick = (list) => list[Math.floor(chance() * list.length)];

const wide = (t, height) => 0.52 * height * t.length;
const text = (t, x, y, height = 14) => ({ text: t, at: [x, y], along: [1, 0], width: wide(t, height), height });
// An arrow with its tip at (x, y) that points along u: filled, open or a slash.
const ARROWS = {
  filled: (x, y, u) => ({ fills: [[[x, y], [x - 8 * u, y + 1.4], [x - 8 * u, y - 1.4]]] }),
  open: (x, y, u) => ({ lines: [[[x, y], [x - 8 * u, y + 1.6]], [[x, y], [x - 8 * u, y - 1.6]]] }),
  slash: (x, y) => ({ lines: [[[x - 3, y + 3], [x + 3, y - 3]]] }),
};
const both = (...parts) => ({ arcs: [], pictures: 0, unseen: 0, comments: [], ...Object.fromEntries(["lines", "fills", "texts"].map((k) => [k, parts.flatMap((p) => p[k] ?? [])])) });
const uprights = (xs, y) => xs.map((x) => [[x, 20], [x, y + 5]]);

// The page turned by a quarter, with its texts from bottom to top.
const turned = (c) => {
  const t = ([x, y]) => [y, W - x];
  return { ...c, lines: c.lines.map((l) => l.map(t)), fills: c.fills.map((f) => f.map(t)), texts: c.texts.map((o) => ({ ...o, at: t(o.at), along: [0, -1] })) };
};

// A level dimension with its line whole or with a gap, and its texts.
function level(x0, x1, y, how, texts, gap = null) {
  const inner = how === "filled" ? 8 : 0;
  const pieces = gap ? [[x0 + inner, gap[0]], [gap[1], x1 - inner]] : [[x0 + inner, x1 - inner]];
  return both({ lines: [...uprights([x0, x1], y), ...pieces.map(([a, b]) => [[a, y], [b, y]])], texts }, ARROWS[how](x0, y, -1), ARROWS[how](x1, y, 1));
}
const SCALE = both({ texts: [text("DIMENSIONS IN MM", 40, 392, 10)] }, level(50, 250, 372, "filled", [text("100", 130, 369)]), level(300, 420, 372, "filled", [text("60", 350, 369)]));

const LIMITS = {
  "no limits": () => null,
  "limits beside the number": ({ x, y, w, up, less }) => ({ low: [0.1, -less], texts: [text("+0.10", x + w + 2, y - up - 7, 11), text(`-${less}`, x + w + 2, y - up + 2.5, 11)] }),
  "both limits above the line": ({ x, y, up, lower }) => ({ low: [0, -1], raise: 16, texts: [text(lower, x, y - up)] }),
  "one limit above, one below": ({ x, y, up, lower }) => ({ low: [0, -1], texts: [text(lower, x, y + up + 10)] }),
  "both limits in a gap": ({ x, y, w, lower }) => ({ low: [0, -1], raise: "gap", gap: [x - 3, x + w + 3], texts: [text(lower, x, y + 13)] }),
  // The size stands on the row of one of its limits (#61).
  "limits beside, on the lower row": ({ x, y, w, up, less }) => ({ low: [0.1, -less], texts: [text("+0.10", x + w + 4, y - up - 11, 11), text(`-${less}`, x + w + 4, y - up, 11)] }),
  "limits beside, on the upper row": ({ x, y, w, up, less }) => ({ low: [0.1, -less], raise: 8, texts: [text("+0.10", x + w + 4, y - up - 8, 11), text(`-${less}`, x + w + 4, y - up + 3, 11)] }),
};

// Rows 20 to 50 points apart, a third of them with limits; `up`: how far the numbers of this page stand over their lines.
function rows(kind) {
  const [out, how, up] = [[], pick(["filled", "open", "slash"]), Math.round(from(1, 8))];
  let y = from(50, 70);
  for (let i = 0; i < 5; i += 1) {
    const value = Math.round(100 * (i && chance() < 0.5 ? out.at(-1).value * from(0.985, 1.015) : from(30, 120))) / 100;
    const [x0, t] = [from(20, 570 - 2 * value), value.toFixed(2)];
    const [w, less] = [wide(t, 14), (Math.ceil(from(0, 10)) / 100).toFixed(2)];
    const x = x0 + value - w / 2;
    const has = chance() < 1 / 3 && kind !== "no limits";
    if (has && kind === "both limits above the line") y += 17;
    const limit = has ? LIMITS[kind]({ x, y, w, up, less, lower: (value - less).toFixed(2) }) : null;
    const at = limit?.raise === "gap" ? y - 3 : y - up - (limit?.raise ?? 0);
    out.push({ value, x0, x1: x0 + 2 * value, y, low: limit && [limit.low[0], -Number(less)], part: level(x0, x0 + 2 * value, y, how, [text(t, x, at), ...(limit?.texts ?? [])], limit?.gap) });
    y += from(has && /below|gap/.test(kind) ? 28 : 20, 50);
  }
  return { content: both(...out.map((o) => o.part), { texts: [text("DIMENSIONS IN MM", 40, 392, 10)] }), places: out.map((o) => ({ ...o, says: { value: o.value, low: o.low } })) };
}

// Narrow places (N) with their arrows outside and wide ones (W) with them inside, on one line. `gap`: the line is
// open for the numbers of the wide places. `how`: which numbers stand there.
function chain(how, gap) {
  const order = pick(["W", "NW", "WN", "NWN", "WNW", "WW", "WWN"]);
  const y = 120;
  let x = from(90, 160);
  const list = [...order].map((k) => {
    const long = 2 * Math.round(k === "N" ? from(9, 14) : from(30, 48));
    x += long;
    return { k, x0: x - long, x1: x, y, value: long / 2 };
  });
  const says = list.map(({ value }) => value);
  const i = Math.floor(chance() * list.length);
  if (how === "changed" && list.length > 1) { const j = (i + 1) % list.length; [says[i], says[j]] = [says[j], says[i]]; }
  if (how === "copied" && list.length > 1) says[i] = says[(i + 1) % list.length];
  if (how === "missing") says[i] = null;
  const parts = [{ lines: uprights([list[0].x0, ...list.map((p) => p.x1)], y) }];
  const add = (u, at) => parts.push(ARROWS.filled(at, y, u));
  for (const [n, p] of list.entries()) {
    const [before, after] = [list[n - 1]?.k, list[n + 1]?.k];
    // The arrow between a narrow and a wide place serves both.
    if (p.k === "N") { add(1, p.x0); add(-1, p.x1); }
    else { if (before !== "N") add(-1, p.x0); if (after !== "N") add(1, p.x1); }
  }
  const [first, last] = [list[0], list.at(-1)];
  const pieces = [];
  if (first.k === "N") pieces.push([first.x0 - 40, first.x0 - 8]);
  if (last.k === "N") pieces.push([last.x1 + 8, last.x1 + 40]);
  for (const [n, p] of list.entries()) {
    const [m, t] = [(p.x0 + p.x1) / 2, says[n] === null ? null : String(says[n])];
    if (p.k === "W") pieces.push(...(gap ? [[p.x0 + 8, m - 11], [m + 11, p.x1 - 8]] : [[p.x0 + 8, p.x1 - 8]]));
    if (!t) continue;
    const w = wide(t, 10);
    if (p.k === "N" && n === 0) parts.push({ texts: [text(t, p.x0 - 38, y - 3, 10)] });
    else if (p.k === "N" && p === last) parts.push({ texts: [text(t, p.x1 + 38 - w, y - 3, 10)] });
    else parts.push({ texts: [text(t, m - w / 2, p.k === "W" && gap ? y + 3.5 : y - 3, 10)] });
  }
  parts.push({ lines: pieces.map(([a, b]) => [[a, y], [b, y]]) });
  return { content: both(...parts, SCALE), places: list.map((p, n) => ({ ...p, says: says[n] === null ? null : { value: says[n], low: null } })), known: ["100", "60"] };
}

// Right, changed, copied or missing: what stands at these places.
function numbers(values, how) {
  const says = [...values];
  const i = Math.floor(chance() * says.length);
  const j = (i + 1) % says.length;
  if (how === "changed") [says[i], says[j]] = [says[j], says[i]];
  if (how === "copied") says[i] = says[j];
  if (how === "missing") says[i] = null;
  return says;
}
const placed = (list, says, y) => list.map(([x0, x1], n) => ({ x0, x1, y: y(n), says: says[n] === null ? null : { value: says[n], low: null } }));
const gapped = (x0, x1, y, value) => {
  const [t, m] = [value === null ? "" : String(value), (x0 + x1) / 2];
  return level(x0, x1, y, "filled", t ? [text(t, m - wide(t, 10) / 2, y + 3.5, 10)] : [], [m - 11, m + 11]);
};

// Two views side by side, each with a size on the same line, and nothing between them (#48).
function views(how) {
  const [a, b, c] = [30, 25, 30].map((v) => 2 * Math.round(from(v, 2.2 * v)));
  const x = Math.round(from(30, 90));
  const list = [[x, x + a], [x + a + b, x + a + b + c]];
  const says = numbers([a / 2, c / 2], how);
  return { content: both(...list.map(([x0, x1], n) => gapped(x0, x1, 120, says[n])), SCALE), places: placed(list, says, () => 120), known: ["100", "60"] };
}

// Rows from one edge whose lines touch each other and the outline, as the rules of a table do (#48).
function steps(how) {
  const [x, y, by] = [Math.round(from(60, 160)), 90, from(18, 30)];
  let long = 0;
  const list = Array.from({ length: 6 }, () => [x, x + (long += 2 * Math.round(from(16, 32)))]);
  const says = numbers(list.map(([x0, x1]) => (x1 - x0) / 2), how);
  const outline = { lines: [[[x, 20], [x + long, 20]], [[x, 60], [x + long, 60]], [[x, 20], [x, 60]], [[x + long, 20], [x + long, 60]]] };
  return { content: both(outline, ...list.map(([x0, x1], n) => gapped(x0, x1, y + by * n, says[n])), SCALE), places: placed(list, says, (n) => y + by * n), known: ["100", "60"] };
}

const KINDS = {
  ...Object.fromEntries(Object.keys(LIMITS).map((k) => [`rows, ${k}`, () => rows(k)])),
  ...Object.fromEntries(["right", "changed", "copied", "missing"].flatMap((how) => [false, true].map((gap) => [`chains, ${gap ? "with a gap" : "whole line"}, numbers ${how}`, () => chain(how, gap)]))),
  ...Object.fromEntries([["two views on one line", views], ["rows that touch", steps]].flatMap(([name, make]) => ["right", "changed", "copied", "missing"].map((how) => [`${name}, numbers ${how}`, () => make(how)]))),
};

const near = (p, q) => Math.hypot(p[0] - q[0], p[1] - q[1]) < 0.6;
const marked = (s) => s.look || s.fits === false || !s.points.length;
// Of one page: its sizes, as true or false for right, the number of those that are wrong without a mark, the right ones that
// ask for a look, the lines without a number that are not told, and the listed lines that have one.
function judge(got, { places, known = [] }, turn) {
  const at = (x, y) => (turn ? [y, W - x] : [x, y]);
  const on = (points, p) => points.length === 2 && [[0, 1], [1, 0]].some(([i, k]) => near(points[i], at(p.x0, p.y)) && near(points[k], at(p.x1, p.y)));
  const is = (s, p) => p.says && Math.abs(s.value - p.says.value) < 1e-6 && on(s.points, p) && (s.tolerance?.upper ?? null) === (p.says.low?.[0] ?? null) && (s.tolerance?.lower ?? null) === (p.says.low?.[1] ?? null);
  const listed = got.others.filter((o) => o.why === "line").map(({ box }) => [[0, 3], [1, 2]].map(([i, k]) => [(box[i][0] + box[k][0]) / 2, (box[i][1] + box[k][1]) / 2]));
  const sizes = got.sizes.filter((s) => !known.includes(s.text));
  const found = places.filter((p) => p.says).map((p) => sizes.find((s) => is(s, p)));
  const bare = places.filter((p) => !p.says);
  return {
    text: sizes.map((s) => `${s.text} ${s.tolerance ? [s.tolerance.upper, s.tolerance.lower] : ""} at ${s.points.map((p) => p.map(Math.round)).join(" to ")}${marked(s) ? " (marked)" : ""}`).join("; "),
    right: found.map(Boolean), silent: sizes.filter((s) => !marked(s) && !places.some((p) => is(s, p))).length, asked: found.filter((s) => s && marked(s) && s.fits !== false).length,
    bare: bare.length, untold: bare.filter((p) => !listed.some((l) => on(l, p)) && !sizes.some((s) => marked(s) && on(s.points, p))).length, extra: listed.filter((l) => !bare.some((p) => on(l, p)) && places.some((p) => on(l, p) && found[places.indexOf(p)])).length + listed.filter((l) => !places.some((p) => on(l, p))).length,
  };
}

const zero = () => ({ sizes: 0, right: 0, silent: 0, asked: 0, bare: 0, untold: 0, extra: 0 });
const HEAD = ["", "Sizes", "Right", "Wrong without a mark", "Right, but asks for a look", "Lines without a number", "not told", "Listed, though no line lacks a number"];
const table = [];
const sums = readers.map(zero);
let lost = 0;
for (const [n, [kind, make]] of Object.entries(KINDS).entries()) {
  if (!kind.includes(only)) continue;
  seed = 17_023 + 7919 * n; // each kind by itself, so that parts can run side by side
  const all = readers.map(zero);
  let gone = 0;
  for (let i = 0; i < PAGES; i += 1) {
    const [sheet, turn] = [make(), chance() < 0.25];
    const content = turn ? turned(sheet.content) : sheet.content;
    const got = readers.map((read) => judge(read(structuredClone(content), turn ? { width: H, height: W } : { width: W, height: H }), sheet, turn));
    if (list) for (const [k, g] of got.entries()) if (g.silent || g.untold || g.extra || g.right.includes(false)) console.log(`${kind} ${i}, reader ${k + 1}: ${JSON.stringify(g)}\n  is ${sheet.places.map((p) => `${p.says ? [p.says.value, p.says.low] : "-"} at ${p.x0.toFixed(1)}-${p.x1.toFixed(1)}, ${p.y.toFixed(1)}`).join("; ")}\n  read ${g.text}`);
    for (const [k, g] of got.entries()) for (const sum of [all[k], sums[k]]) {
      sum.sizes += g.right.length;
      sum.right += g.right.filter(Boolean).length;
      for (const key of ["silent", "asked", "bare", "untold", "extra"]) sum[key] += g[key];
    }
    if (got[1]) gone += got[1].right.filter((ok, n) => ok && !got[0].right[n]).length;
  }
  lost += gone;
  table.push([kind, all, gone]);
}
table.push(["**all**", sums, lost]);
const cell = (all, key) => all.map((n) => n[key]).reverse().join(" → ");
console.log(`| ${[...HEAD, ...(readers[1] ? ["Right before, not now"] : [])].join(" | ")} |\n${"|---".repeat(HEAD.length + (readers[1] ? 1 : 0))}|`);
for (const [kind, all, gone] of table) console.log(`| ${[kind, all[0].sizes, ...["right", "silent", "asked"].map((k) => cell(all, k)), all[0].bare, ...["untold", "extra"].map((k) => cell(all, k)), ...(readers[1] ? [gone] : [])].join(" | ")} |`);
if (!readers[1] && !only) {
  assert.equal(sums[0].silent, 0, "a wrong size without a mark");
  assert.equal(sums[0].extra, 0, "a line is told that has its number");
  assert.ok(sums[0].right > 0.9 * sums[0].sizes && sums[0].untold < 0.08 * sums[0].bare, "less is right, or told, than before");
}
