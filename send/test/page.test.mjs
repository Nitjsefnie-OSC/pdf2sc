// The page of the Worker in headless Chrome, from the form to the bucket and back. The script of the robot check is
// answered here, so nothing goes to the network. Original code.
// The browser: CHROME, else google-chrome. The pictures go to send/target/pictures.

import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { open, sleep } from "../../web/tests/chrome.mjs";
import { build } from "../build.mjs";
import { HTML, local, PDF, STEP } from "./local.mjs";

const target = fileURLToPath(new URL("../target/", import.meta.url));
const ROBOT = `globalThis.turnstile = { render(place, o) { this.o = o; setTimeout(() => o.callback("good")); return "w"; }, reset() { setTimeout(() => this.o.callback("good")); } };`;
let t;
let page;
let files;
const asked = [];

before(async () => {
  files = await mkdtemp(join(tmpdir(), "pdf2sc-send-"));
  await mkdir(join(target, "pictures"), { recursive: true });
  await build(join(target, "test-page"));
  await writeFile(join(files, "customer secret.pdf"), PDF);
  await writeFile(join(files, "part.step"), STEP);
  await writeFile(join(files, "web.pdf"), HTML);
  t = await local({ page: join(target, "test-page"), host: "127.0.0.1" });
  page = await open(process.env.CHROME ?? "google-chrome", files);
  await page.send("Fetch.enable", { patterns: [{ urlPattern: "https://*" }] });
});
after(async () => {
  await page?.close();
  await t?.close();
  await rm(files, { recursive: true, force: true });
});

// Answers the requests that leave the page while `until` is waited for.
async function wait(expression) {
  for (const end = Date.now() + 20_000; Date.now() < end; await sleep(50)) {
    for (const { method, params } of page.events.splice(0)) {
      if (method !== "Fetch.requestPaused") continue;
      asked.push(params.request.url);
      await page.send("Fetch.fulfillRequest", { requestId: params.requestId, responseCode: 200, responseHeaders: [{ name: "content-type", value: "text/javascript" }], body: Buffer.from(ROBOT).toString("base64") });
    }
    if (await page.run(expression).catch(() => false)) return;
  }
  throw new Error(`never true: ${expression}; ${await page.run("document.body.innerText")}`);
}
const id = (name) => `document.getElementById("${name}")`;
const text = (name) => page.run(`${id(name)}.textContent`);
const click = (selector) => page.run(`document.querySelector(${JSON.stringify(selector)}).click()`);
async function go(width = 390, height = 844) {
  await page.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 2, mobile: true });
  await page.send("Page.navigate", { url: "about:blank" });
  await page.send("Page.navigate", { url: t.url.href });
  await wait(`document.documentElement.dataset.ready === "yes" && (${id("closed")}.hidden === false || typeof turnstile === "object")`);
}
async function choose(field, name) {
  const { root } = await page.send("DOM.getDocument");
  const { nodeId } = await page.send("DOM.querySelector", { nodeId: root.nodeId, selector: `#${field}` });
  await page.send("DOM.setFileInputFiles", { nodeId, files: [join(files, name)] });
}
async function picture(name) {
  const { data } = await page.send("Page.captureScreenshot", { format: "png", captureBeyondViewport: true });
  await writeFile(join(target, "pictures", `${name}.png`), Buffer.from(data, "base64"));
}

test("nothing is chosen beforehand, and each thing that is missing is said", async () => {
  await go();
  assert.equal(await page.run(`document.querySelectorAll("input:checked").length`), 0);
  const press = async (says) => {
    await click("#send-place button");
    assert.match(await text("send-status"), says);
  };
  await press(/Choose a drawing first/);
  await choose("drawing", "customer secret.pdf");
  await press(/private or public/);
  await click("[value=private]");
  await press(/may share/);
  assert.deepEqual(await t.keys(), []);
  await picture("form");
});

test("it fits on a small phone", async () => {
  for (const width of [390, 320]) {
    await go(width);
    assert.ok(await page.run("document.documentElement.scrollWidth <= innerWidth"), `${width} pixels`);
    assert.ok(await page.run(`[...document.querySelectorAll("button, input:not([type=radio], [type=checkbox])")].every((e) => e.hidden || !e.offsetHeight || e.offsetHeight >= 44)`), "each button is as large as a finger");
  }
});

test("send, read the code, delete", async () => {
  await go();
  await choose("drawing", "customer secret.pdf");
  await choose("step", "part.step");
  await page.run(`${id("note")}.value = "a hole is missing"`);
  await click("[value=public]");
  await click("#may-share");
  await wait(`turnstile.o !== undefined`);
  await click("#send-place button");
  await wait(`!${id("sent")}.hidden`);
  const code = await text("code");
  assert.match(code, /^([0-9a-z]{4}-){5}[0-9a-z]{4}$/);
  assert.equal(await page.run("document.activeElement.id"), "sent-title");
  await picture("sent");
  const keys = await t.keys();
  assert.equal(keys.length, 3);
  const record = await (await t.bucket.get(keys.find((k) => k.endsWith("record.json")))).text();
  assert.ok(!record.includes("secret"), "the name of the file is not sent");
  assert.match(record, /"choice":"public".*a hole is missing/);

  await page.run(`${id("delete-code")}.value = "0000"`);
  await click("#delete-place button");
  await wait(`/not a code/.test(${id("delete-status")}.textContent)`);
  await page.run(`${id("delete-code")}.value = ${JSON.stringify(code)}`);
  await click("#delete-place button");
  await wait(`/It is deleted/.test(${id("delete-status")}.textContent)`);
  assert.deepEqual(await t.keys(), []);
});

test("a file of another kind: the page says so, keeps what was typed, and nothing stays behind", async () => {
  await go();
  await choose("drawing", "web.pdf");
  await page.run(`${id("note")}.value = "still here"`);
  await click("[value=private]");
  await click("#may-share");
  await click("#send-place button");
  await wait(`/not a PDF/.test(${id("send-status")}.textContent)`);
  assert.equal(await page.run(`${id("note")}.value`), "still here");
  assert.equal(await page.run(`${id("send-fields")}.disabled`), false);
  assert.deepEqual(await t.keys(), []);
});

test("the page asks only itself and the robot check", async () => {
  assert.ok(asked.length);
  assert.ok(asked.every((url) => url === "https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit"), asked.join());
  const response = await fetch(t.url);
  const policy = response.headers.get("content-security-policy");
  assert.match(policy, /default-src 'none'.*frame-ancestors 'none'/);
  assert.ok((await response.text()).includes(policy.split("; frame-ancestors")[0]), "the header and the page say the same");
});

test("closed: no button to send, and the one to delete stays", async () => {
  const open_ = t;
  t = await local({ page: join(target, "test-page"), host: "127.0.0.1", open: "no" });
  try {
    await go();
    assert.match(await text("closed"), /closed at the moment/);
    assert.equal(await page.run(`document.querySelectorAll("#send button").length`), 0);
    assert.equal(await page.run(`${id("send-fields")}.disabled`), true);
    assert.equal(await page.run(`document.querySelectorAll("#delete button").length`), 1);
  } finally {
    await t.close();
    t = open_;
  }
});
