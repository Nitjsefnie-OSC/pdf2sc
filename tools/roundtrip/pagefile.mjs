// Writes the file of docs/format.md for each PDF, with the modules of the built page itself: what a person saves who
// has confirmed each size that is joined to its lines and does not contradict them. For the tests of the plugin (#7).
// Uses pdf.js (Mozilla, Apache-2.0) as the page does. Original code.
// Usage: node tools/roundtrip/pagefile.mjs <built page> <pdf.min.mjs> <out folder> <pdf>...

import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { basename, dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [built, engine, out, ...files] = process.argv.slice(2);
const load = (path, version = "") => import(pathToFileURL(resolve(path)).href + version);
const warn = console.warn;
console.warn = () => {}; // pdf.js misses the canvas of a browser, which reading does not need
const pdfjs = await load(engine);
console.warn = warn;
pdfjs.GlobalWorkerOptions.workerSrc = pathToFileURL(resolve(dirname(engine), "pdf.worker.min.mjs")).href;
// By the address with the version that the modules use for each other (web/stamp.py).
const version = (await readFile(join(built, "proposals.js"), "utf8")).match(/work\.js(\?[^"]*)?"/)[1] ?? "";
const names = ["content.js", "linework.js", "read.js", "proposals.js", "filled-in.js", "work.js", "judge.js", "check.js", "schema.js"];
const [{ content }, { linework, projection }, { readPage }, { propose }, { setUnit }, { app, newWork }, { agrees }, { problems, write }, { default: schemas }] = await Promise.all(names.map((name) => load(join(built, name), version)));

await mkdir(out, { recursive: true });
for (const file of files) {
  const bytes = await readFile(file);
  const sha256 = createHash("sha256").update(bytes).digest("hex");
  const doc = await pdfjs.getDocument({ data: new Uint8Array(bytes), verbosity: 0 }).promise;
  const page = await doc.getPage(1);
  const { width, height } = page.getViewport({ scale: 1 });
  const layers = await doc.getOptionalContentConfig();
  const found = await content(page, pdfjs.OPS, layers);
  const result = { ...readPage(found, { width, height }), lines: await linework(page, pdfjs.OPS, layers), projection: projection(found.texts) };
  await doc.loadingTask.destroy();
  const work = newWork({ sha256, kind: "pdf", pages: 1 }, 1, { width, height, unit: "pt" });
  app.work = work;
  propose(work, result);
  const said = work.drawing.unit_from !== "drawing";
  if (said) { // the page has filled one in and asks for a look, and the person says mm
    setUnit(work, "mm");
    work.drawing.unit_from = "person";
  }
  // A key is random on the page. Here it is made from the place in the list, so that a file written again is the same.
  for (const [i, d] of work.dimensions.entries()) {
    d.key = (i + 1).toString(16).padStart(16, "0");
    d.confirmed = d.kind === "note" || (d.points.length > 0 && agrees(d, work.drawing) !== false);
  }
  const wrong = problems(work, schemas);
  if (wrong.length) throw new Error(`${basename(file)}: ${wrong[0]}`);
  const name = `${basename(file, ".pdf")}.pdf2sc.json`;
  await writeFile(join(out, name), write(work));
  const n = (work.drawing.lines ?? []).reduce((sum, l) => sum + l.lines.length + l.arcs.length, 0);
  console.log(`${name}: ${work.dimensions.filter((d) => d.confirmed).length} of ${work.dimensions.length} confirmed, scale ${result.scale.state}, projection ${work.drawing.projection}, ${n} lines${said ? ", the person said mm" : ""}`);
}
