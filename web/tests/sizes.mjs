// The Rust library (reader/src/sizes, #167) finds the plain sizes that the page's own reader (read.js) finds, on the first
// page of each PDF: their kind, their value, their line, and whether something is doubtful. What differs stands with its reason
// in reader/tests/differences.json. A difference that is not in it fails, and so does one that is in it and is gone.
// One thing no list can allow: the library never calls a size sure that the page doubts or does not have. Original code, no packages.
// Usage: node web/tests/sizes.mjs <built page> <example program "sizes" of reader/> [--list <differences.json> [--write]] <file.pdf or folder>...
// Without a list only that last rule counts, for the many drawings that a script makes.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { basename, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

import { lost } from "./doubts-of.mjs";

const args = process.argv.slice(2);
const write = args.includes("--write");
const at = args.indexOf("--list");
const listFile = at < 0 ? null : args.splice(at, 2)[1];
const [dir, program, ...given] = args.filter((a) => a !== "--write");
const inFolder = (g) => readdirSync(g, { recursive: true }).filter((n) => n.endsWith(".pdf")).sort().map((n) => join(g, n));
const files = given.flatMap((g) => (statSync(g).isDirectory() ? inFolder(g) : [g]));
assert.ok(files.length, "no PDF is given");

const load = (name) => import(pathToFileURL(resolve(dir, name)).href);
const warn = console.warn;
console.warn = () => {}; // pdf.js misses the canvas of a browser, which reading does not need
const pdfjs = await load("pdf.min.mjs");
console.warn = warn;
pdfjs.GlobalWorkerOptions.workerSrc = pathToFileURL(resolve(dir, "pdf.worker.min.mjs")).href;
const [{ content }, { readPage }] = [await load("content.js"), await load("read.js")];

async function byPage(file) {
  const doc = await pdfjs.getDocument({ data: new Uint8Array(readFileSync(file)), verbosity: 0 }).promise;
  const page = await doc.getPage(1);
  const { width, height } = page.getViewport({ scale: 1 });
  const got = readPage(await content(page, pdfjs.OPS, await doc.getOptionalContentConfig()), { width, height });
  await doc.loadingTask.destroy();
  return got;
}

function byRust(list) {
  const run = spawnSync(resolve(program), list, { encoding: "utf8", maxBuffer: 1 << 28 });
  assert.equal(run.status, 0, run.stderr);
  const lines = run.stdout.trimEnd().split("\n").map((line) => JSON.parse(line));
  assert.equal(lines.length, list.length, "one line for each file");
  return lines;
}

const away = (p, q) => Math.hypot(p[0] - q[0], p[1] - q[1]);
const PLAIN = ["length", "diameter", "radius"];
const HARMLESS = /^(?:THRU(?: ALL)?|counterbore|countersink)$/i;
// A plain size that the page has no question about. One with a tolerance or a count is none: the library does not read these yet.
const isSure = (s) => s.points.length > 0 && s.fits === true && s.sure >= 0.8 && !s.others.length && !s.look && !s.reference
  && !s.tolerance && s.count === 1 && (!s.words || HARMLESS.test(s.words));

// Are both at the same line or circle? The points on a circle can be other ones.
function sameLine(a, b) {
  if (a.points.length !== b.points.length) return false;
  if (a.points.length !== 2) return a.points.every((p, i) => away(p, b.points[i]) < 0.5) || a.fits === b.fits;
  const [[p, q], [r, s]] = [a.points, b.points];
  return Math.min(Math.max(away(p, r), away(q, s)), Math.max(away(p, s), away(q, r))) < 0.5;
}

// What is not the same for one size, as words; a doubt of the library is named by its code.
function unlike(page, rust) {
  const out = [];
  const say = (what, a, b) => { if (a !== b) out.push(`${what} ${a}, not ${b}`); };
  say("kind", rust.kind, page.kind);
  say("value", rust.value, page.value);
  say("reference", rust.reference, Boolean(page.reference));
  say("basic", rust.basic, page.basic);
  say("count", rust.count, page.count);
  say("fits", rust.fits, page.fits);
  if (!sameLine(page, rust)) out.push(rust.points.length ? (page.points.length ? "another line" : "a line, the page has none") : "no line, the page has one");
  if (isSure(page) && !rust.sure) out.push(`asks: ${[...new Set(rust.doubts.map(([code]) => code))].join(", ") || "reference"}`);
  out.push(...lost(page.hints, rust.doubts.map(([code]) => code)));
  return out;
}

const name = (s) => `${s.kind} ${s.text ?? "?"} at ${s.at.map(Math.round).join(",")}`;

// All differences on one page: {size, what}, and those that are never allowed.
function compare(page, rust) {
  const [out, never] = [[], []];
  const add = (size, what) => out.push({ size, what });
  if (rust.refused) return { out: page.sizes.length ? [{ size: "the page", what: `refused: ${rust.refused}` }] : [], never, both: 0 };
  for (const [what, a, b] of [["unit", rust.unit, page.unit], ["scale", rust.scale, page.scale.state], ["foreign", rust.foreign, page.foreign ?? null]]) if (a !== b) add("the sheet", `${what} ${a}, not ${b}`);
  const [p, r] = [page.scale.perPoint, rust.perPoint];
  if (Boolean(p) !== Boolean(r) || (p && Math.abs(p / r - 1) > 0.002)) add("the sheet", `perPoint ${r}, not ${p}`);
  const left = new Set(rust.sizes);
  const plain = page.sizes.filter((s) => PLAIN.includes(s.kind));
  // The nearest pairs first, and of two at one place the one with the same value.
  const pairs = plain.flatMap((s) => rust.sizes.map((t) => ({ s, t, d: away(s.at, t.at) + (s.value === t.value ? 0 : 4) }))).filter(({ d }) => d < 14).sort((x, y) => x.d - y.d);
  const seen = new Map();
  for (const { s, t } of pairs) if (!seen.has(s) && left.delete(t)) seen.set(s, t);
  for (const s of plain) {
    const t = seen.get(s);
    if (!t) add(name(s), "only the page has it");
    else for (const what of unlike(s, t)) add(name(s), what);
    if (t?.sure && !isSure(s)) never.push(`${name(s)}: ${s.hints.join(" ") || `count ${s.count}, words ${s.words}, tolerance ${Boolean(s.tolerance)}`}`);
  }
  for (const t of left) {
    add(name(t), "only the library has it");
    if (t.sure) never.push(`${name(t)}: the page does not have it`);
  }
  return { out, never, both: seen.size, sure: plain.filter(isSure).length, own: rust.sizes.filter((t) => t.sure).length };
}

const started = performance.now();
const rust = byRust(files);
const spent = performance.now() - started;
const known = listFile && existsSync(listFile) ? JSON.parse(readFileSync(listFile, "utf8")) : { reasons: {}, files: {} };
// By its place under tests/: many files have the same name.
const placeOf = (file) => file.split("\\").join("/").match(/(?:^|\/)tests\/(.+)$/)?.[1] ?? basename(file);
const key = ({ size, what }) => `${size} | ${what}`;
const now = {};
const sum = { sizes: 0, sure: 0, own: 0, differences: 0 };
let failed = 0;
const fail = (text) => {
  failed += 1;
  console.error(text);
};
for (const [i, file] of files.entries()) {
  const { out, never, both, sure = 0, own = 0 } = compare(await byPage(file), rust[i]);
  sum.sizes += both;
  sum.sure += sure;
  sum.own += own;
  sum.differences += out.length;
  for (const text of never) fail(`${file}: the library is sure, the page is not: ${text}`);
  if (!listFile) continue;
  const old = new Map((known.files[placeOf(file)] ?? []).map((d) => [key(d), d]));
  const list = out.map((d) => ({ ...d, why: old.get(key(d))?.why ?? "?" }));
  if (list.length) now[placeOf(file)] = list;
  for (const d of list) if (d.why === "?" && !write) fail(`${file}: a new difference: ${key(d)}`);
  for (const d of list) old.delete(key(d));
  if (!write) for (const d of old.values()) fail(`${file}: this difference is gone, take it off the list: ${key(d)}`);
}
if (listFile && !write) {
  const used = new Set(Object.values(known.files).flat().map((d) => d.why));
  for (const why of used) if (!known.reasons[why]) fail(`the list gives no reason for ${why}`);
  for (const why of Object.keys(known.reasons)) if (!used.has(why)) fail(`no difference has the reason ${why}`);
}
if (write) {
  const rows = Object.entries(now).map(([file, list]) => `    ${JSON.stringify(file)}: [\n${list.map((d) => `      ${JSON.stringify(d)}`).join(",\n")}\n    ]`);
  const reasons = Object.entries(known.reasons).map(([why, text]) => `    ${JSON.stringify(why)}: ${JSON.stringify(text)}`);
  writeFileSync(listFile, `{\n  "reasons": {\n${reasons.join(",\n")}\n  },\n  "files": {\n${rows.join(",\n")}\n  }\n}\n`);
}
console.log(`${files.length} files, ${sum.sizes} sizes in both, sure: page ${sum.sure}, library ${sum.own}; ${sum.differences} differences, ${Math.round(spent)} ms for the library; ${failed} faults`);
process.exit(failed ? 1 : 0);
