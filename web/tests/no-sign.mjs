// A number across a round part without a sign for a diameter, which the reader took as one (#301): from the PDF to the question "Is this
// one round part?", to the part after a yes, and to the lengths after a no. The sheets are those of tests/round-or-flat, all made up.
// Without a browser: the modules of the built page, its reader and its rules. The buttons are pressed in asked.mjs.
// Usage: node web/tests/no-sign.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { pageReader } from "./pdf.mjs";
import { app, from, newWork, propose } from "./sheet.mjs";

const dir = process.argv[2];
const read = await pageReader(dir);
const { asLengths, withoutSign } = await from("no-sign.js");
const { problems } = await from("check.js");
const { default: schemas } = await from("schema.js");
const module = await WebAssembly.compile(await readFile(join(dir, "rules.bin")));

// The rules, as rules-worker.js asks them for what make.js hands over.
async function look(work, told = {}) {
  const all = (await WebAssembly.instantiate(module, {})).exports;
  const question = { ...told, file: work, no_sign: withoutSign(work.dimensions, app.reading), unread: [] };
  const bytes = new TextEncoder().encode(JSON.stringify(question));
  const at = all.room(bytes.length) >>> 0; // first: it can move the memory
  new Uint8Array(all.memory.buffer, at, bytes.length).set(bytes);
  const length = all.look(bytes.length) >>> 0;
  return JSON.parse(Buffer.from(all.memory.buffer, all.said() >>> 0, length).toString("utf8"));
}

const folder = await mkdtemp(join(tmpdir(), "no-sign-"));
const made = spawnSync("python3", ["-I", fileURLToPath(new URL("../../tests/round-or-flat/make.py", import.meta.url)), folder], { encoding: "utf8" });
assert.equal(made.status, 0, made.stderr);
const truth = JSON.parse(await readFile(join(folder, "truth.json"), "utf8"));

async function opened(name) {
  const result = await read(await readFile(join(folder, `${name}.pdf`)));
  assert.equal(result.state, "read", name);
  const { width, height } = result;
  const work = newWork({ sha256: "0".repeat(64), kind: "pdf", pages: 1 }, 1, { width, height, unit: "pt" });
  app.work = work;
  propose(work, result);
  return work;
}
const isOf = (kind) => (d) => d.kind === kind;
const texts = (work, kind) => work.dimensions.filter(isOf(kind)).map((d) => d.text);

// One sheet, step by step: a bushing, and no diameter has its sign.
{
  const work = await opened("bushing-plain");
  assert.deepEqual(texts(work, "diameter").sort(), ["\u00d824", "\u00d844"]);
  const before = structuredClone(work.dimensions);
  const asks = await look(work);
  assert.equal(asks.what, "round", JSON.stringify(asks));
  assert.match(asks.text, /^Is this one round part\? The sizes (44, 24|24, 44) have no sign for a diameter, and are taken as such\.$/);
  // Lit up is the length on the sheet, from edge to edge: 44 mm and 24 mm at 1:1.
  const long = [0, 2].map((i) => Math.round((Math.hypot(asks.points[i + 1][0] - asks.points[i][0], asks.points[i + 1][1] - asks.points[i][1]) * 25.4) / 72));
  assert.deepEqual(long.sort(), [24, 44]);
  const yes = await look(work, { round: asks.choices[0].round });
  assert.equal(yes.state, "can", JSON.stringify(yes));
  assert.equal(yes.measures, "60 x 44 x 44 mm");
  assert.deepEqual(work.dimensions, before, "a question and a yes change no size");
  // No: both are lengths again, as on the sheet, with the two ends that a length has.
  asLengths(work.dimensions, app.reading);
  assert.deepEqual(texts(work, "diameter"), []);
  const now = work.dimensions.filter((d) => ["44", "24"].includes(d.text));
  assert.deepEqual(now.map((d) => [d.kind, d.points.length, d.confirmed]), [["length", 2, false], ["length", 2, false]]);
  assert.deepEqual(problems(work, schemas), []);
  const no = await look(work, { not_round: true });
  assert.ok(no.state !== "can" && no.what !== "round", JSON.stringify(no));
  // What the person has confirmed as a diameter stays one, and the other one is a length.
  const again = await opened("bushing-plain");
  const own = again.dimensions.find(isOf("diameter"));
  own.confirmed = true;
  asLengths(again.dimensions, app.reading);
  assert.deepEqual(again.dimensions.filter(isOf("diameter")), [own]);
}

// Each sheet: no part can be saved before the yes when the reader took a diameter without its sign, and after a no nothing that it took
// is left as one.
let [taken, asked] = [0, 0];
for (const name of Object.keys(truth)) {
  const work = await opened(name);
  const all = Object.keys(withoutSign(work.dimensions, app.reading));
  if (!all.length) continue;
  taken += 1;
  const said = await look(work);
  assert.notEqual(said.state, "can", `${name}: nothing was asked`);
  asked += said.what === "round";
  asLengths(work.dimensions, app.reading);
  assert.ok(all.every((i) => work.dimensions[i].kind === "length"), name);
  assert.deepEqual(problems(work, schemas), [], name);
  assert.notEqual((await look(work, { not_round: true })).what, "round", name);
}
assert.ok(asked >= 20, `${asked} of ${taken}`);
await rm(folder, { recursive: true });
console.log(`A diameter without its sign: ${taken} sheets have one that the reader took, ${asked} ask whether the part is round, and none is saved before.`);
