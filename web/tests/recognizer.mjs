// Starts the text recognition of the built page in Node, for tests without a browser (#6, #31). Original code, no packages.

import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { gunzipSync } from "node:zlib";

// `dir`: the built page.
export async function recognizer(dir) {
  const { startOcr } = await import(pathToFileURL(resolve(dir, "scan-ocr.js")).href);
  const all = await readFile(join(dir, "letters.bin"));
  const n = all.readUInt32LE(0);
  const files = Object.entries(JSON.parse(all.subarray(4, 4 + n))).map(([name, [at, long]]) => [name, all.subarray(4 + n + at, 4 + n + at + long)]);
  const file = Object.fromEntries(files);
  // The core is a plain script that also runs in Node.
  const core = { exports: {} };
  new Function("module", "exports", "require", "__dirname", "__filename", await readFile(join(dir, "tesseract-core.mjs"), "utf8"))(core, core.exports, createRequire(import.meta.url), dir, "core.js");
  return startOcr(core.exports, file["core.wasm"], gunzipSync(file["eng.traineddata.gz"]));
}
