// Checks files of dimensions on the command line (#3): node format/check.mjs <file>...
// Ends with 1 when one of them is wrong. Original code, no packages.

import { readFile } from "node:fs/promises";
import { read } from "./check.js";

const schema = JSON.parse(await readFile(new URL("pdf2sc-1.schema.json", import.meta.url), "utf8"));
const names = process.argv.slice(2);
if (!names.length) {
  console.error("usage: node format/check.mjs <file>...");
  process.exit(2);
}
for (const name of names) {
  const { file, problems } = read(await readFile(name), schema);
  if (file) console.log(`${name}: ok, ${file.dimensions.length} dimensions`);
  else {
    process.exitCode = 1;
    for (const p of problems) console.error(`${name}: ${p}`);
  }
}
