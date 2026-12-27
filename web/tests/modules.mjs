// The list of the modules that read a page (engine.js): each one stands after all that it imports, or the page cannot open a
// drawing at all, and Node does not show it (#111). Usage: node web/tests/modules.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";

const read = (name) => readFile(join(process.argv[2], name), "utf8");
const list = JSON.parse((await read("engine.js")).match(/const READING = (\[[^\]]*\])/)[1].replace(/\?v=[^"]*/g, ""));
assert.equal(new Set(list).size, list.length, "each module once");
for (const [i, name] of list.entries()) {
  for (const [, other] of (await read(name)).matchAll(/^(?:import|export)\b.*from "\.\/([^"?]+)/gm)) {
    const at = list.indexOf(other);
    assert.ok(at >= 0 && at < i, `${name} needs ${other}, which is ${at < 0 ? "not in the list" : "after it"}`);
  }
}
console.log(`The ${list.length} modules that read a page: each after those that it needs.`);
