// The receiving side, called as a stranger would call it, in Cloudflare's local simulator. Original code.
// Usage: npm ci --ignore-scripts --prefix send && npm test --prefix send

import assert from "node:assert/strict";
import { afterEach, beforeEach, test } from "node:test";
import { keysOf, network } from "../src/check.js";
import { ALL_PER_DAY, BUCKET, BYTES_PER_DAY, DAY_MS, KEEP_DAYS, MAX_FILE, SENDER_DELETES, SENDER_PER_DAY, UNFINISHED_MS } from "../src/limits.js";
import { HTML, JPG, local, PDF, PNG, STEP, TIFF } from "./local.mjs";

const WHOLE = ["drawing", "record.json", "whole"]; // what a sending without a note and a STEP file has
let t;
beforeEach(async () => { t = await local(); });
afterEach(() => t.close());

const from = (n) => ({ "cf-connecting-ip": `198.51.100.${n}` });
const counter = async () => (await t.mf.getDurableObjectNamespace("COUNTER")).getByName("all");

test("a drawing and its STEP file arrive with the choice, and nothing says who sent them", async () => {
  const { status, body } = await t.form({ choice: "public", note: "Ø12 was read as 012", contact: "a@example.org", files: { drawing: PDF.length, step: STEP.length } });
  assert.equal(status, 201);
  assert.match(body.code, /^[0-9a-z]{24}$/);
  assert.equal((await t.file(body.code, "drawing", PDF)).status, 200);
  assert.equal((await t.file(body.code, "step", STEP)).status, 200);
  assert.equal((await t.confirm(body.code)).status, 200);
  assert.deepEqual(await t.keys(), ["drawing", "person.json", "record.json", "step", "whole"].map((n) => `sent/${body.code}/${n}`));
  const text = await (await t.bucket.get(`sent/${body.code}/record.json`)).text();
  const { sent, delete_by, ...record } = JSON.parse(text);
  assert.deepEqual(record, { format: 1, code: body.code, choice: "public", files: { drawing: PDF.length, step: STEP.length } }, "the note and the address lie apart");
  const person = await (await t.bucket.get(`sent/${body.code}/person.json`)).text();
  assert.deepEqual(JSON.parse(person), { note: "Ø12 was read as 012", contact: "a@example.org" });
  assert.equal((Date.parse(delete_by) - Date.parse(sent)) / DAY_MS, KEEP_DAYS);
  assert.ok(KEEP_DAYS + 7 < 365, "also with a fetch each week all is gone within 12 months");
  assert.ok(!(text + person).includes("192.0.2.1"), "no address in the record");
  assert.deepEqual(t.verified, [{ secret: "a-secret", response: "good" }], "the address is not passed on");
});

test("each kind of drawing is known by its content", async () => {
  for (const [i, bytes] of [PDF, PNG, JPG, TIFF].entries()) await t.send({}, from(i), bytes);
  assert.equal((await t.keys()).length, 12);
});

test("too large", async () => {
  assert.equal((await t.form({ files: { drawing: MAX_FILE + 1 } })).status, 413);
  assert.equal((await t.form({ files: { drawing: 10, step: MAX_FILE + 1 } })).status, 413);
  // The form says a small size and a large file comes.
  const { body } = await t.form();
  assert.equal((await t.file(body.code, "drawing", new Uint8Array(MAX_FILE + 1))).status, 413);
  assert.equal((await t.file(body.code, "drawing", new Uint8Array(PDF.length + 1))).status, 400);
  assert.equal((await t.form({ note: "x".repeat(20_000) })).status, 413);
  assert.equal((await t.form({ note: "x".repeat(2001) })).status, 400);
  assert.deepEqual(await t.keys(), [`sent/${body.code}/record.json`]);
});

test("a file of the full size is taken", async () => {
  const large = new Uint8Array(MAX_FILE);
  large.set(PDF);
  const code = await t.send({}, {}, large);
  assert.equal((await t.bucket.head(`sent/${code}/drawing`)).size, MAX_FILE);
});

test("a wrong type is not kept, whatever it is called", async () => {
  for (const [i, [role, bytes]] of [["drawing", HTML], ["drawing", STEP], ["step", PDF]].entries()) {
    const files = role === "step" ? { drawing: PDF.length, step: bytes.length } : { drawing: bytes.length };
    const { body } = await t.form({ files }, from(i));
    assert.equal((await t.file(body.code, role, bytes, { "content-type": "application/pdf" })).status, 415);
    assert.deepEqual(await t.keys(), [], "nothing is left, not even the form");
    assert.equal((await t.remove(body.code)).status, 404);
  }
});

test("no choice, no tick, no files", async () => {
  for (const more of [{ choice: undefined }, { choice: "" }, { choice: "both" }, { mayShare: false }, { mayShare: "yes" }, { files: undefined }, { files: {} }, { files: { step: 5 } }, { files: { drawing: 0 } }, { files: { drawing: "5" } }]) {
    const { status, body } = await t.form(more);
    assert.equal(status, 400, JSON.stringify(more));
    assert.ok(body.error);
  }
  assert.equal((await t.call("POST", "/api/send", "no form")).status, 400);
  assert.equal((await t.call("POST", "/api/send", "null")).status, 400);
  assert.deepEqual([await t.keys(), t.verified], [[], []]);
});

test("a name with a path in it has no way in", async () => {
  for (const more of [{ name: "../../x.pdf" }, { files: { "../../x.pdf": 5, drawing: 5 } }, { code: "../../x" }]) assert.equal((await t.form(more)).status, 400);
  const { body } = await t.form();
  for (const role of ["..%2F..%2Fx.pdf", "drawing%2F..%2Fx", "record.json", "", "constructor"]) assert.equal((await t.file(body.code, role, PDF)).status, 404, role);
  for (const code of [`../${body.code}`, `${body.code}/../x`, "..", ""]) assert.equal((await t.file(code, "drawing", PDF)).status, 404, code);
  assert.deepEqual(await t.keys(), [`sent/${body.code}/record.json`]);
});

test("robots, other sites, and a token of another page", async () => {
  for (const token of ["bad", "elsewhere", "other"]) assert.equal((await t.form({ token })).status, 403);
  for (const token of ["", undefined, 5, "x".repeat(2049)]) assert.equal((await t.form({ token })).status, 403);
  assert.equal(t.verified.length, 3);
  assert.equal((await t.form({}, { origin: "https://example.com" })).status, 403);
  assert.deepEqual(await t.keys(), []);
});

test("too many from one sender, and an IPv6 network is one sender", async () => {
  for (let i = 0; i < SENDER_PER_DAY; i += 1) assert.equal((await t.form()).status, 201);
  assert.match((await t.form()).body.error, /one sender/);
  for (let i = 0; i < SENDER_PER_DAY; i += 1) assert.equal((await t.form({}, { "cf-connecting-ip": `2001:db8:1:2::${i + 1}` })).status, 201);
  assert.equal((await t.form({}, { "cf-connecting-ip": "2001:db8:1:2:ffff::1" })).status, 429);
  assert.equal((await t.form({}, { "cf-connecting-ip": "2001:db8:1:3::1" })).status, 201);
  assert.equal(network("2001:db8::1"), network("2001:0db8:0:0:1::"));
});

test("too many of everybody in a day, by number and by size", async () => {
  const c = await counter();
  const now = Date.now();
  const sizes = { drawing: MAX_FILE, step: 0 };
  const fit = Math.floor(BYTES_PER_DAY / MAX_FILE);
  assert.ok(fit < ALL_PER_DAY);
  for (let i = 0; i < fit; i += 1) assert.equal(await c.reserve(`a${i}`, `10.0.0.${i}`, sizes, now), "ok");
  assert.equal(await c.reserve("b", "10.0.1.1", sizes, now), "day");
  assert.equal(await c.reserve("c", "10.0.1.1", { drawing: BYTES_PER_DAY % MAX_FILE, step: 0 }, now), "ok", "what is left can be used");
  assert.equal(await c.reserve("d", "10.0.1.1", { drawing: 1, step: 0 }, now), "day");
});

test("the number for a day ends it, and the next day begins again", async () => {
  const c = await counter();
  const now = Date.now();
  const small = { drawing: 1, step: 0 };
  for (let i = 0; i < ALL_PER_DAY; i += 1) assert.equal(await c.reserve(`a${i}`, `10.0.0.${i}`, small, now), "ok");
  assert.equal((await t.form()).status, 429);
  assert.equal(await c.reserve("next", "10.0.0.1", small, now + DAY_MS), "ok");
});

test("the bucket has an end", async () => {
  const c = await counter();
  const sizes = { drawing: MAX_FILE, step: MAX_FILE };
  let room = "ok";
  let taken = 0;
  for (let i = 0; room === "ok"; i += 1) {
    room = await c.reserve(`c${i}`, `10.0.${i % 200}.1`, sizes, Date.now() + Math.floor(i / 10) * DAY_MS);
    if (room === "ok") taken += 2 * MAX_FILE;
  }
  assert.equal(room, "full");
  assert.ok(taken <= BUCKET && taken + 2 * MAX_FILE > BUCKET);
});

test("delete with a right and a wrong code", async () => {
  const [code, other] = [await t.send(), await t.send()];
  const wrong = `${code.slice(0, -1)}${code.endsWith("0") ? "1" : "0"}`;
  assert.equal((await t.remove(wrong)).status, 404);
  for (const bad of ["", "abc", undefined, 5, `../${other}`]) assert.equal((await t.remove(bad)).status, 400);
  assert.equal((await t.keys()).length, 6);
  // As a person types it from paper.
  assert.equal((await t.remove(` ${code.toUpperCase().match(/.{4}/g).join("-").replaceAll("0", "O")} `)).status, 200);
  assert.deepEqual(await t.keys(), WHOLE.map((n) => `sent/${other}/${n}`));
  assert.equal((await t.remove(code)).status, 404);
  assert.equal((await t.file(code, "drawing", PDF)).status, 404, "a deleted sending does not come back");
});

test("codes cannot be tried without end", async () => {
  const code = await t.send();
  for (let i = 0; i < SENDER_DELETES; i += 1) assert.equal((await t.remove("0".repeat(24))).status, 404);
  assert.equal((await t.remove(code)).status, 429);
  assert.equal((await t.remove(code, from(9))).status, 200);
});

test("a file comes once", async () => {
  const code = await t.send();
  assert.equal((await t.file(code, "drawing", PDF)).status, 409);
  assert.equal((await t.file(code, "step", STEP)).status, 409, "a STEP file that the form did not name");
  assert.equal((await t.keys()).length, 3, "the first one stays");
});

test("a delete while a file comes in wins", async () => {
  const c = await counter();
  const { body } = await t.form();
  assert.equal(await c.begin(body.code, "drawing", PDF.length), "ok");
  assert.equal((await t.remove(body.code)).status, 200);
  // The file is in the bucket after the delete, and the Worker is ended before it looks: the night deletes it.
  await t.bucket.put(`sent/${body.code}/drawing`, PDF);
  assert.equal(await c.arrived(body.code, "drawing"), false);
  assert.equal((await t.confirm(body.code)).status, 404);
  await t.night();
  assert.deepEqual(await t.keys(), []);
  assert.equal((await t.remove(body.code)).status, 404);
});

test("only a confirmed sending counts; what was never confirmed goes in the next night", async () => {
  const { body: { code } } = await t.form({ note: "a note", contact: "a@example.org", files: { drawing: PDF.length, step: STEP.length } });
  assert.equal((await t.confirm(code)).status, 409);
  await t.file(code, "drawing", PDF);
  assert.equal((await t.confirm(code)).status, 409, "a file is missing");
  assert.equal((await t.file(code, "step", STEP)).status, 200);
  for (const bad of ["0".repeat(24), "", undefined, `../${code}`]) assert.equal((await t.confirm(bad)).status, 404);
  assert.ok(!(await t.keys()).some((k) => k.endsWith("/whole")));
  // All files are here, but the page never said so. A night a few minutes later leaves it, because it may still come.
  await t.night(Date.now() + 5 * 60_000);
  assert.equal((await t.keys()).length, 4);
  await t.night(Date.now() + UNFINISHED_MS + 60_000);
  assert.deepEqual(await t.keys(), []);
  assert.equal((await t.confirm(code)).status, 404, "too late");
  assert.ok(UNFINISHED_MS < DAY_MS / 2, "the next night, not the one after");
});

test("a confirmation whose answer was lost can come again", async () => {
  const code = await t.send();
  assert.equal((await t.confirm(code)).status, 200);
  await t.night(Date.now() + DAY_MS);
  assert.equal((await t.keys()).length, 3);
});

test("no confirmation comes between the night's look and its deleting", async () => {
  const c = await counter();
  const { body } = await t.form();
  await t.file(body.code, "drawing", PDF);
  assert.deepEqual(await c.old(Date.now() + DAY_MS), [body.code]);
  assert.equal((await t.confirm(body.code)).status, 404);
  assert.equal(await c.confirm(body.code), false);
});

test("one night never asks the bucket for more than it deletes in one call", async () => {
  const c = await counter();
  for (let i = 0; i < 210; i += 1) assert.equal(await c.reserve(`c${i}`, `10.0.${i}.1`, { drawing: 1, step: 0 }, Date.now() + Math.floor(i / 10) * DAY_MS), "ok");
  const codes = await c.old(Date.now() + 100 * DAY_MS);
  assert.ok(codes.length > 0 && codes.flatMap(keysOf).length <= 1000);
});

test("the night deletes what is old, what stopped half way, and the senders", async () => {
  const whole = await t.send();
  const half = (await t.form({ files: { drawing: PDF.length, step: STEP.length } })).body.code;
  await t.file(half, "drawing", PDF);
  await t.night(Date.now() + 1000);
  assert.equal((await t.keys()).length, 5);
  await t.night(Date.now() + DAY_MS + 60_000);
  assert.deepEqual(await t.keys(), WHOLE.map((n) => `sent/${whole}/${n}`));
  assert.equal((await t.remove(half, from(3))).status, 404);
  await t.night(Date.now() + (KEEP_DAYS - 1) * DAY_MS);
  assert.equal((await t.keys()).length, 3);
  await t.night(Date.now() + KEEP_DAYS * DAY_MS + 60_000);
  assert.deepEqual(await t.keys(), []);
});

test("nothing gives out a file or a list", async () => {
  const code = await t.send();
  for (const path of ["/", "/api/send", "/api/file/drawing", `/sent/${code}/drawing`, `/api/file/${code}`, "/api/list"]) {
    const { status, body } = await t.call("GET", path, undefined, { "x-code": code });
    assert.deepEqual([status, body], [404, { error: "Not found." }], path);
  }
});

test("closed: nothing is taken, and deleting still works", async () => {
  const shut = await local({ open: "no" });
  try {
    assert.deepEqual((await shut.call("GET", "/api/open")).body, { open: false });
    assert.equal((await shut.form()).status, 503);
    assert.equal((await shut.remove("0".repeat(24))).status, 404);
  } finally {
    await shut.close();
  }
  assert.deepEqual((await t.call("GET", "/api/open")).body, { open: true, sitekey: "a-site-key" });
});
