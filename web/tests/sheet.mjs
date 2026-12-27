// A small made-up page for the tests of the reader: a plate with a length of 60 or a hole of Ø20 and other texts near
// it, read with the modules of the built page (the first argument of the test). Original code, no packages.

import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

// By the address with the version that the modules use for each other (web/stamp.py): else `app` is there twice.
const version = (await readFile(resolve(process.argv[2], "proposals.js"), "utf8")).match(/work\.js(\?[^"]*)?"/)[1] ?? "";
export const from = (name) => import(pathToFileURL(resolve(process.argv[2], name)).href + version);
const { readPage } = await from("read.js");
export const { leftOut, mayConfirm, propose } = await from("proposals.js");
export const { app, newWork } = await from("work.js");

export const K = 72 / 25.4;
export const PAGE = { width: 842, height: 595 };
const wide = (s, size) => [...s].reduce((n, c) => n + (c === " " || c === "." ? 0.278 : 0.56), 0) * size;
export const put = (text, x, y, height = 10) => ({ text, at: [x, y], along: [1, 0], width: wide(text, height), height });
const arrow = ([x, y], [u, v]) => [[x, y], [x - 9 * u - 1.5 * v, y - 9 * v + 1.5 * u], [x - 9 * u + 1.5 * v, y - 9 * v - 1.5 * u]];
export function dimension(out, a, b) {
  const long = Math.hypot(b[0] - a[0], b[1] - a[1]);
  const way = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
  out.lines.push([a, b, false]);
  out.fills.push(arrow(b, way), arrow(a, [-way[0], -way[1]]));
}

// A plate of 120 x 70 at 1:1. `near`: [text, right, down, size] from the first letter of the number.
export function sheet(number, near = [], { hole = false, more = [] } = {}) {
  const out = { texts: [], lines: [], arcs: [], fills: [], pictures: 0, tooMuch: false };
  dimension(out, [100, 500], [100 + 120 * K, 500]);
  out.texts.push(put("120", 260, 497), put("DIMENSIONS IN MM", 500, 560));
  dimension(out, [60, 480], [60, 480 - 70 * K]);
  out.texts.push({ text: "70", at: [57, 390], along: [0, -1], width: 11, height: 10 });
  let [x, y] = [170, 297];
  if (hole) {
    const [cx, cy, r] = [400, 200, 10 * K];
    out.arcs.push({ centre: [cx, cy], radius: r, from: 0, sweep: 2 * Math.PI, ends: [[cx + r, cy], [cx + r, cy]], points: [], dash: false });
    out.fills.push(arrow([cx + r, cy], [-1, 0]));
    out.lines.push([[cx + r, cy], [500, cy], false]);
    [x, y] = [503, cy + 3.5];
  } else dimension(out, [100, 300], [100 + 60 * K, 300]);
  out.texts.push(put(number, x, y), ...near.map(([t, dx, dy, size]) => put(t, x + dx, y + dy, size)), ...more);
  return out;
}

// Reads a page and says what the list of the page would hold.
export function read(content) {
  const result = readPage(content, PAGE);
  const work = newWork({ sha256: "0".repeat(64), kind: "pdf", pages: 1 }, 1, { ...PAGE, unit: "pt" });
  propose(work, result);
  const scale = { from: [0, 0], to: [120 * K, 0], distance: 120, text: "120" };
  work.drawing.scale ??= scale;
  app.work = work;
  return { result, work, offered: work.dimensions.filter((d) => mayConfirm(d, work.drawing)), hints: app.reading.hints };
}

export const L = { hole: false };
export const H = { hole: true };
