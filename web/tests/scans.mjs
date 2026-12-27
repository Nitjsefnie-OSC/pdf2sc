// Measures the reader of scans (#4, #5, #6) on pictures whose true sizes are known: the drawings of tests/drawings,
// painted by the built page itself in headless Chrome and made worse (scan-worse.mjs), and two scans of a book of the
// US Navy (tests/scans). It fails when a size comes without a mark, or when the numbers get worse than in KNOWN.
// Usage: node web/tests/scans.mjs <built page> <folder> <chrome> <number of the kind, or "public"> [-v]
// Original code, no packages.

import assert from "node:assert/strict";
import { readdir, readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { gunzipSync } from "node:zlib";
import { begin } from "./hands.mjs";
import { add, count, HEAD, row, zero } from "./scan-count.mjs";
import { KINDS, placeOn } from "./scan-worse.mjs";

const verbose = process.argv.includes("-v");
const [dir, , , which] = process.argv.slice(2);
// At least so many right, at most so many wrong without a doubt of their own: a little below what was measured.
const KNOWN = [[109, 0], [107, 0], [107, 0], [105, 0], [100, 0], [96, 0], [99, 0], [98, 0], [84, 0]];
const PUBLIC = { clevis: [0, 0], pivot: [4, 0] };

const load = (name) => import(pathToFileURL(resolve(dir, name)).href);
const { readScan } = await load("scan.js");
const { startOcr } = await load("scan-ocr.js");

async function recognizer() {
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
async function painter() {
  const h = await begin("scans", { width: 500, height: 400 });
  const engine = (await readFile(join(dir, "app.js"), "utf8")).match(/engine\.js\?v=[\w.-]+/)[0];
  const paint = async (file, kind, dpi) => {
    const bytes = (await readFile(file)).toString("base64");
    const [w, height, text] = await h.run(`(async () => {
      const engine = await import(new URL("${engine}", location.href).href);
      const bytes = Uint8Array.from(atob("${bytes}"), (c) => c.charCodeAt(0));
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
  };
  return { paint, end: () => h.end() };
}

const recognize = await recognizer();
const { paint, end } = await painter();
const lines = [];
let slow = 0;
function measure(name, sizes, pic, dpi, at, near) {
  const start = performance.now();
  const got = readScan(pic, { width: (pic.w * 72) / dpi, height: (pic.h * 72) / dpi, unit: "pt" }, recognize);
  slow = Math.max(slow, performance.now() - start);
  assert.ok(got.sizes.every((s) => s.crop?.w > 0), `${name}: a piece of the picture for each size`);
  const n = count(sizes, got, at, near, (s) => lines.push(`  ${name}: ${s}`));
  assert.equal(n.silent, 0, `${name}: a size without a mark`);
  return n;
}

try {
  if (which === "public") {
    const truth = JSON.parse(await readFile(new URL("../../tests/scans/truth.json", import.meta.url), "utf8"));
    for (const [name, { dpi, sizes }] of Object.entries(truth)) {
      const pic = await paint(new URL(`../../tests/scans/${name}.png`, import.meta.url).pathname, "png");
      const n = measure(name, sizes, pic, dpi, ([x, y]) => [(x * 72) / dpi, (y * 72) / dpi], 18);
      console.log(row(`${name} (US Navy)`, n));
      const [right, bare] = PUBLIC[name];
      assert.ok(n.right + n.rightDoubt >= right && n.wrongBare <= bare, `${name}: worse than before`);
    }
  } else {
    const [name, dpi, make] = KINDS[which];
    const truth = JSON.parse(await readFile(new URL("../../tests/drawings/truth.json", import.meta.url), "utf8"));
    const files = (await readdir(new URL("../../tests/drawings/", import.meta.url))).filter((f) => f.endsWith(".pdf")).sort();
    let all = zero();
    for (const file of files) {
      const pic = make(await paint(new URL(`../../tests/drawings/${file}`, import.meta.url).pathname, "pdf", dpi), dpi);
      all = add(all, measure(file, truth[file.replace(".pdf", "")].sizes, pic, dpi, placeOn(KINDS[which], (pic.w * 72) / dpi, (pic.h * 72) / dpi), 16));
    }
    if (which === "0") console.log(HEAD);
    console.log(row(name, all));
    const [right, bare] = KNOWN[which];
    assert.ok(all.right + all.rightDoubt >= right && all.wrongBare <= bare, `${name}: worse than before`);
  }
  console.log(`scans ${which}: ok, the slowest took ${Math.round(slow)} ms`);
} finally {
  if (verbose) console.log(lines.join("\n"));
  await end();
}
process.exit(process.exitCode ?? 0); // the core keeps a handle open
