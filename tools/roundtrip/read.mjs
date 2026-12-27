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
const [{ content }, { readPage }] = [await load(join(modules, "content.js")), await load(join(modules, "read.js"))];
const { OPS } = pdfjs;
const MOST_KINDS = 20;

// The kind of each path of an operator list, by its index: its width in points, and whether it is whole, dashed or a chain
// of long and short dashes, as middle lines are.
function kinds({ fnArray, argsArray }) {
  const out = new Map();
  const stack = [];
  let state = { scale: 1, width: 1, dash: "" };
  const grow = (m) => { state.scale *= Math.sqrt(Math.abs(m[0] * m[3] - m[1] * m[2])); };
  for (const [i, op] of fnArray.entries()) {
    const args = argsArray[i];
    if (op === OPS.save || op === OPS.paintFormXObjectBegin) {
      stack.push({ ...state });
      if (op === OPS.paintFormXObjectBegin && args[0]) grow(args[0]);
    } else if (op === OPS.restore || op === OPS.paintFormXObjectEnd) state = stack.pop() ?? state;
    else if (op === OPS.transform) grow(args);
    else if (op === OPS.setLineWidth) [state.width] = args;
    else if (op === OPS.setDash) state.dash = !args[0]?.length ? "" : new Set([...args[0]].filter((_, k) => k % 2 === 0).map((x) => Math.round(x * 100))).size > 1 ? "chain" : "dash";
    else if (op === OPS.setGState) for (const [key, value] of args[0]) if (key === "LW") state.width = value;
    if (op === OPS.constructPath) out.set(i, `${Math.round(state.width * state.scale * 100) / 100} ${state.dash}`);
  }
  return out;
}

// The lines and arcs of the page for each kind of line, taken with the reader's own content.js. `more`: there are too
// many kinds, so some are not here.
async function byKind(page, layers) {
  const list = await page.getOperatorList();
  const kind = kinds(list);
  const every = [...new Set(kind.values())].sort((a, b) => parseFloat(b) - parseFloat(a));
  const out = [];
  for (const one of every.slice(0, MOST_KINDS)) {
    const keep = list.fnArray.map((op, i) => !kind.has(i) || kind.get(i) === one);
    const part = { fnArray: list.fnArray.filter((_, i) => keep[i]), argsArray: list.argsArray.filter((_, i) => keep[i]) };
    const only = { getViewport: (o) => page.getViewport(o), getOperatorList: async () => part, getTextContent: async () => ({ items: [] }), getAnnotations: async () => [] };
    const { lines, arcs } = await content(only, OPS, layers);
    if (lines.length || arcs.length) out.push({ width: parseFloat(one), chain: one.endsWith("chain"), lines: lines.map(([a, b, dash]) => [a, b, dash ?? false]), arcs });
  }
  return { drawn: out, more: every.length > MOST_KINDS };
}

for (const file of files) {
  let out;
  try {
    const doc = await pdfjs.getDocument({ data: new Uint8Array(await readFile(file)), verbosity: 0 }).promise;
    const page = await doc.getPage(1);
    const { width, height } = page.getViewport({ scale: 1 });
    const layers = await doc.getOptionalContentConfig();
    const found = await content(page, OPS, layers);
    out = { page: { width, height }, read: readPage(found, { width, height }), texts: found.texts.map(({ text, at }) => ({ text, at })), ...await byKind(page, layers) };
    await doc.loadingTask.destroy();
  } catch (error) {
    out = { error: String(error?.message ?? error) };
  }
  process.stdout.write(`${JSON.stringify(out)}\n`);
}
