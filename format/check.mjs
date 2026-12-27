// Checks files of dimensions on the command line (#3): node format/check.mjs <file>...
// Ends with 1 when one of them is wrong. Original code, no packages.

import { readFile } from "node:fs/promises";
import { read } from "./check.js";

const schema = async (n) => JSON.parse(await readFile(new URL(`pdf2sc-${n}.schema.json`, import.meta.url), "utf8"));
const schemas = { 1: await schema(1), 2: await schema(2) };
const names = process.argv.slice(2);
if (!names.length) {
  console.error("usage: node format/check.mjs <file>...");
  process.exit(2);
}
for (const name of names) {
  const { file, problems } = read(await readFile(name), schemas);
  if (file) console.log(`${name}: ok, ${file.dimensions.length} dimensions`);
  else {
    process.exitCode = 1;
    for (const p of problems) console.error(`${name}: ${p}`);
  }
}
