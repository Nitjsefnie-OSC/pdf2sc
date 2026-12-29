// What the tests of the reader of scans have in common (#4, #5, #6): the built reader with its text recognition in Node, the
// built page in headless Chrome that paints a file, and small sheets with sizes that are known. Original code, no packages.

import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { gunzipSync } from "node:zlib";
import { pages, png } from "./files.mjs";
import { begin } from "./hands.mjs";

const dir = process.argv[2];

const load = (name) => import(pathToFileURL(resolve(dir, name)).href);
export const { readScan } = await load("scan.js");
const { startOcr } = await load("scan-ocr.js");

export async function recognizer() {
  const all = await readFile(join(dir, "letters.bin"));
  const n = all.readUInt32LE(0);
  const files = Object.entries(JSON.parse(all.subarray(4, 4 + n))).map(([name, [at, long]]) => [name, all.subarray(4 + n + at, 4 + n + at + long)]);
  const file = Object.fromEntries(files);
  // The core is a plain script that also runs in Node.
  const core = { exports: {} };
  new Function("module", "exports", "require", "__dirname", "__filename", await readFile(join(dir, "tesseract-core.mjs"), "utf8"))(core, core.exports, createRequire(import.meta.url), dir, "core.js");
  return startOcr(core.exports, file["core.wasm"], gunzipSync(file["eng.traineddata.gz"]));
}

// Has the page itself paint a file: {w, h, g}, at so many dots per inch, or as a picture is.
export async function paintIn(h, bytes, kind, dpi) {
  const engine = (await readFile(join(h.dir, "app.js"), "utf8")).match(/engine\.js\?v=[\w.-]+/)[0];
  const [w, height, text] = await h.run(`(async () => {
    const engine = await import(new URL("${engine}", location.href).href);
    const bytes = Uint8Array.from(atob("${bytes.toString("base64")}"), (c) => c.charCodeAt(0));
    await engine.openDrawing(new Blob([bytes]), "${kind}");
    const page = await engine.openPage(1);
    const k = ${dpi ? `${dpi} / 72` : 1};
    const [w, h] = [Math.round(page.width * k), Math.round(page.height * k)];
    const c = new OffscreenCanvas(w, h).getContext("2d");
    c.drawImage(await engine.openDetail([k, 0, 0, k, 0, 0], w, h), 0, 0);
    const { data } = c.getImageData(0, 0, w, h);
    let text = "";
    const g = new Uint8Array(w * h).map((_, i) => 0.299 * data[4 * i] + 0.587 * data[4 * i + 1] + 0.114 * data[4 * i + 2] + 0.5);
    for (let i = 0; i < g.length; i += 32768) text += String.fromCharCode(...g.subarray(i, i + 32768));
    return [w, h, btoa(text)];
  })()`);
  return { w, h: height, g: new Uint8Array(Buffer.from(text, "base64")) };
}

export async function painter(name = "scans") {
  const h = await begin(name, { width: 500, height: 400 });
  return { paint: async (file, kind, dpi) => paintIn(h, await readFile(file), kind, dpi), file: h.file, end: () => h.end() };
}

export function pngOf({ w, h, g }) {
  const rows = Buffer.alloc((w + 1) * h);
  for (let y = 0; y < h; y += 1) rows.set(g.subarray(y * w, (y + 1) * w), y * (w + 1) + 1);
  return png(w, h, rows);
}

const MM = 72 / 25.4;
// A sheet with only these lengths on it, in millimeters, drawn `scale` times as large: `level` ones above each other, `upright` ones beside
// each other, read from below. [1.375, "13/8"] in place of a number: its length and what stands there. `gap`: the
// numbers stand in a gap of their line; `bare`: no arrows. `words`: [x, y, size, text, turn], from the lower left corner in points; turn: UP, HEAD_DOWN. `drawn`: more PDF.
export const UP = "0 1 -1 0"; // on its side, read from below
export const HEAD_DOWN = "-1 0 0 -1";
export function sheetOf({ level = [], upright = [], words = [], scale = 1, gap = false, bare = false, drawn = "" }) {
  const out = ["0.8 w", drawn];
  const text = (x, y, size, t, turn = "1 0 0 1") => out.push(`BT /F1 ${size} Tf ${turn} ${x.toFixed(2)} ${y.toFixed(2)} Tm (${t}) Tj ET`);
  const line = (...p) => out.push(`${p.slice(0, 2).join(" ")} m ${p.slice(2).join(" ")} l S`);
  const said = (list) => list.map((v) => (Array.isArray(v) ? v : [v, String(v)]));
  const head = (x, y, [dx, dy]) => !bare && out.push(`${x} ${y} m ${x + 9 * dx - 1.6 * dy} ${y + 9 * dy + 1.6 * dx} l ${x + 9 * dx + 1.6 * dy} ${y + 9 * dy - 1.6 * dx} l f`);
  said(level).forEach(([v, t], i) => {
    const [x0, x1, y] = [60, 60 + v * scale * MM, 540 - 40 * i];
    const [middle, half] = [(x0 + x1) / 2, 3.9 * t.length + 8];
    if (gap) for (const [a, b] of [[x0, middle - half], [middle + half, x1]]) line(a, y, b, y);
    else line(x0, y, x1, y);
    for (const [x, way] of [[x0, 1], [x1, -1]]) [head(x, y, [way, 0]), line(x, y - 8, x, y + 4)];
    text(middle - 3.9 * t.length, y + (gap ? -5 : 4), 14, t);
  });
  said(upright).forEach(([v, t], i) => {
    const [y0, y1, x] = [60, 60 + v * scale * MM, 580 + 40 * i];
    const [middle, half] = [(y0 + y1) / 2, 3.9 * t.length + 8];
    if (gap) for (const [a, b] of [[y0, middle - half], [middle + half, y1]]) line(x, a, x, b);
    else line(x, y0, x, y1);
    for (const [y, way] of [[y0, 1], [y1, -1]]) [head(x, y, [0, way]), line(x - 4, y, x + 8, y)];
    text(x + (gap ? 5 : -4), middle - 3.9 * t.length, 14, t, UP);
  });
  for (const word of words) text(...word);
  return pages(1, out.join("\n"), { box: "0 0 842 595", resources: "/Font << /F1 4 0 R >>", more: ["<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"] });
}
