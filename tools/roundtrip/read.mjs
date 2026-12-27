// Reads PDFs with the page's own reader (web/page/read.js, #6) and writes what it found as JSON, one line for each
// file. It gets nothing but the PDF. For the builder it adds the lines of the sheet, apart by their kind. Uses
// pdf.js (Mozilla, Apache-2.0) as the page does. Original code.
// Usage: node tools/roundtrip/read.mjs <folder with the reader's modules> <pdf.min.mjs> <pdf>...

import { readFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [modules, engine, ...files] = process.argv.slice(2);
const load = (path) => import(pathToFileURL(resolve(path)).href);
const warn = console.warn;
console.warn = () => {}; // pdf.js misses the canvas of a browser, which reading does not need
const pdfjs = await load(engine);
console.warn = warn;
pdfjs.GlobalWorkerOptions.workerSrc = pathToFileURL(resolve(dirname(engine), "pdf.worker.min.mjs")).href;
const parts = ["content.js", "linework.js", "read.js"].map((name) => load(join(modules, name)));
const [{ content }, { linework, projection }, { readPage }] = await Promise.all(parts);
const { OPS } = pdfjs;

// The kinds of lines as the builder takes them. `more`: there are more kinds or lines than a file may hold.
const forBuilder = (kinds) => ({
  drawn: (kinds ?? []).map(({ width, dash, lines, arcs }) => ({
    width,
    chain: dash === "chain",
    lines: lines.map(([x, y, u, v]) => [[x, y], [u, v], dash !== "none"]),
    arcs: arcs.map(([x, y, radius, from, sweep]) => ({ centre: [x, y], radius, from, sweep, dash: dash !== "none" })),
  })),
  more: !kinds,
});

for (const file of files) {
  let out;
  try {
    const doc = await pdfjs.getDocument({ data: new Uint8Array(await readFile(file)), verbosity: 0 }).promise;
    const page = await doc.getPage(1);
    const { width, height } = page.getViewport({ scale: 1 });
    const layers = await doc.getOptionalContentConfig();
    const found = await content(page, OPS, layers);
    out = { page: { width, height }, read: readPage(found, { width, height }), texts: found.texts.map(({ text, at }) => ({ text, at })), ...forBuilder(await linework(page, OPS, layers)), projection: projection(found.texts) };
    await doc.loadingTask.destroy();
  } catch (error) {
    out = { error: String(error?.message ?? error) };
  }
  process.stdout.write(`${JSON.stringify(out)}\n`);
}
