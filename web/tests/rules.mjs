// The rules of the plugin as the page gets them (#152): the built file needs nothing from outside, answers as said.mjs shows it
// in a browser, says that it cannot when it is given nonsense, and is quick. And each answer in words.
// Usage: node web/tests/rules.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import vm from "node:vm";
import { from } from "./sheet.mjs";

const { inWords } = await from("rules.js");
const bytes = await readFile(join(process.argv[2], "rules.bin"));
assert.deepEqual(WebAssembly.Module.imports(new WebAssembly.Module(bytes)), [], "nothing from outside");

// The worker of the page, with this process as its page.
const heard = [];
const self = { postMessage: (data) => heard.shift()(data) };
vm.runInNewContext(await readFile(join(process.argv[2], "rules-worker.js"), "utf8"), { self, WebAssembly, TextEncoder, TextDecoder, Uint8Array });
self.onmessage({ data: { bytes } });
const ask = async (text) => JSON.parse(await new Promise((done) => {
  heard.push(done);
  self.onmessage({ data: { text } });
}));

const example = async (name) => readFile(new URL(`../../format/examples/${name}.pdf2sc.json`, import.meta.url), "utf8");
const sheet = await example("shop-sheet");
const changed = (change) => {
  const file = JSON.parse(sheet);
  change(file);
  return JSON.stringify(file);
};
const words = async (text) => inWords(await ask(text));

let said = await words(sheet);
assert.equal(said.text, "The SolidCraft plugin can build this part. It assumes something that the drawing does not say, and tells you what before it builds.");
assert.deepEqual([said.good, said.known], [true, true]);

said = await words(changed((f) => { f.dimensions[0].confirmed = false; }));
assert.match(said.text, /^1 dimension is still open\. If it is right as it stands, the SolidCraft plugin can build this part\./);
assert.equal(said.good, false);

said = await words(changed((f) => { f.drawing.projection = null; }));
assert.match(said.text, /^The SolidCraft plugin cannot build this part: the sheet does not name its projection\. Say in step 1 where .* You can save all the same: /);

said = await words(changed((f) => {
  for (const d of f.dimensions) d.confirmed = false;
  f.drawing.projection = null;
}));
assert.match(said.text, /^\d+ dimensions are still open\. As the drawing stands now, the SolidCraft plugin could not build this part: /);
assert.doesNotMatch(said.text, /You can save all the same/, "few words while something is open");

said = await words(changed((f) => { f.drawing.lines = null; }));
assert.match(said.text, /no lines of the drawing in the file\. Tick "Write the lines of the drawing into it" below\./);

said = await words(changed((f) => { f.dimensions.find((d) => d.text === ".62").points = []; }));
assert.match(said.text, /a size without a place on the drawing \(size \d+: \.62 in\)\. Mark in step 2 where it belongs\./);
assert.ok(said.size >= 0);

// Whatever comes in, it answers, and the next question is answered too.
for (const text of ["", "{", "[".repeat(1e6), "\u0000", changed((f) => { f.dimensions[0].value = 1e308; }), changed((f) => { f.drawing.scale = null; })]) await ask(text);
assert.equal((await ask(sheet)).state, "can");
assert.match(inWords(null).text, /cannot say now.*You can save all the same/);

// The part as a file (#189): what is missing is a question, and the file is one that begins like a ZIP.
const make = (call, text, picture = null) => new Promise((done) => {
  heard.push(done);
  self.onmessage({ data: { call, text, picture } });
});
const png = Uint8Array.from([137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 2, 0, 0, 0, 1, ...new Uint8Array(40)]);
const question = `{"file":${sheet}}`;
assert.equal(JSON.parse(await make("look", question)).state, "can");
const file = Buffer.from(await make("save", question, png));
assert.equal(file.toString("latin1", 0, 2), "PK");
assert.ok(file.includes(Buffer.from(png)), "the picture is in it, byte for byte");
assert.equal(JSON.parse(await make("save", '{"file":{}}')).state, "cannot");
assert.equal(JSON.parse(await make("look", changed((f) => { f.drawing.projection = null; }).replace(/^/, '{"file":').concat("}"))).what, "projection");

// The page's side of it: only the newest question waits, and an answer that never comes, or a rule that breaks, is "not known".
const { askRules, bring } = await from("rules.js");
assert.equal(await askRules(sheet), null, "nothing was loaded");
const made = [];
globalThis.Worker = class {
  constructor() { made.push(this); }
  postMessage({ text }) { this.asked = text ?? this.asked; }
  terminate() { this.gone = true; }
};
let late = null;
const [wait, stop] = [globalThis.setTimeout, globalThis.clearTimeout];
Object.assign(globalThis, { setTimeout: (f) => { late = f; }, clearTimeout: () => { late = null; } });
bring(bytes, "blob:rules");
const [one, two, three] = ["1", "2", "3"].map(askRules);
assert.equal(await two, undefined, "a newer question took its place");
made[0].onmessage({ data: '{"state":"can"}' });
assert.deepEqual(await one, { state: "can" });
assert.equal(made[0].asked, "3");
late(); // it takes too long
assert.equal(await three, null);
assert.equal(made[0].gone, true);
const four = askRules("4");
made[0].onmessage({ data: '{"state":"can"}' }); // from the one that was stopped
made[1].onmessage({ data: null });
assert.equal(await four, null);
assert.equal(made[1].gone, true);
Object.assign(globalThis, { setTimeout: wait, clearTimeout: stop });

const times = [];
for (let i = 0; i < 50; i += 1) {
  const start = performance.now();
  await ask(sheet);
  times.push(performance.now() - start);
}
console.log(`The rules of the plugin: ok, ${Math.round(bytes.length / 1024)} KB, ${times.sort((a, b) => a - b)[25].toFixed(1)} ms for one answer.`);
