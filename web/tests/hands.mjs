// The hands of the browser tests (#2): a fresh page, a mouse, fingers and keys on it, and the proof that
// nothing left the page. Original code, no packages.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdir, readFile, rm, stat, writeFile } from "node:fs/promises";
import { basename, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { open, serve, sleep } from "./chrome.mjs";

export { sleep };
const j = JSON.stringify;
const KEYS = { ".": 190, Tab: 9, Enter: 13, Escape: 27, " ": 32, Backspace: 8, ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40 };

// A place on the plate of askew.py, in millimeters from its lower left corner, as a point of the page.
export function plate(x, y) {
  const [px, py] = [125 + (x * 72) / 25.4 - 421, 235 + (y * 72) / 25.4 - 297.5];
  const a = (-1.2 * Math.PI) / 180;
  return [421 + px * Math.cos(a) - py * Math.sin(a), 595 - (297.5 + px * Math.sin(a) + py * Math.cos(a))];
}

export async function begin(name, { width = 1280, height = 900, scale = 1, mobile = false, closed = false } = {}) {
  const [dir, out] = [resolve(process.argv[2]), resolve(process.argv[3], name.replace(/\W+/g, "-"))];
  await mkdir(out, { recursive: true });
  const askew = join(out, "askew.pdf");
  const drawn = spawnSync("python3", ["-I", fileURLToPath(new URL("askew.py", import.meta.url)), askew], { encoding: "utf8" });
  assert.equal(drawn.status, 0, drawn.stderr || String(drawn.error));
  const requests = [];
  const site = await serve(dir, requests);
  const page = await open(process.argv[4] ?? "google-chrome", out);
  const { send, run, until, events } = page;
  let loaded = Infinity;

  const h = { ...page, out, dir, askew, requests, site };
  h.id = (name) => `document.getElementById(${j(name)})`;
  h.text = (name) => run(`${h.id(name)}.textContent`);
  h.click = (name) => run(`${h.id(name)}.click()`);
  h.type = (name, value) => run(`{ const e = ${h.id(name)}; e.value = ${j(value)}; e.dispatchEvent(new Event("input", { bubbles: true })); e.dispatchEvent(new Event("change", { bubbles: true })); }`);
  h.says = (text) => until(`${h.id("status")}?.textContent.includes(${j(text)})`);
  // The drawing of askew.py, to mark by hand: what the page has read is put away.
  h.example = async () => {
    await h.choose(askew);
    await h.says("The page has read this drawing");
    await h.click("by-hand");
    await h.says("Turn the drawing upright");
  };
  h.still = async () => {
    await run("new Promise((d) => requestAnimationFrame(() => requestAnimationFrame(d)))");
  };
  h.size = async (w, hh, s = 1, m = false) => {
    await send("Emulation.setDeviceMetricsOverride", { width: w, height: hh, deviceScaleFactor: s, mobile: m });
    await send("Emulation.setTouchEmulationEnabled", { enabled: m });
  };
  h.picture = async (name) => {
    await sleep(700); // until the drawing is sharp
    const { data } = await send("Page.captureScreenshot", { format: "png" });
    await writeFile(join(out, `${name}.png`), Buffer.from(data, "base64"));
  };
  // What the page calls a saved file: after the drawing that was opened last, or after the work that holds one.
  h.stem = "the example"; // the one behind the button of the page
  h.as = (end = ".pdf2sc.json") => `${h.stem}${end}`;
  h.choose = async (...paths) => {
    const from = paths.find((p) => !p.endsWith(".json")) ?? paths.find((p) => p.endsWith("-work.json"));
    if (from) h.stem = basename(from).replace(/(\.pdf2sc-work\.json|\.[^.]*)$/, "");
    const { root } = await send("DOM.getDocument");
    const { nodeId } = await send("DOM.querySelector", { nodeId: root.nodeId, selector: "#file" });
    await send("DOM.setFileInputFiles", { nodeId, files: paths });
  };
  h.file = async (name, bytes) => {
    await writeFile(join(out, name), bytes);
    return join(out, name);
  };
  h.downloaded = async (name) => {
    for (let i = 0; i < 300; i += 1) {
      const size = await stat(join(out, name)).then((s) => s.size, () => 0);
      await sleep(200);
      if (size && (await stat(join(out, name))).size === size) return readFile(join(out, name));
    }
    throw new Error(`${name} was not downloaded`);
  };

  // Where a point of the page is in the window, by the page's own matrix.
  h.at = async ([x, y]) => {
    await h.still();
    const { m, left, top } = await run(`(() => { const c = ${h.id("view")}, b = c.getBoundingClientRect(); return { m: c.dataset.matrix.split(",").map(Number), left: b.left + c.clientLeft, top: b.top + c.clientTop }; })()`);
    return [left + m[0] * x + m[2] * y + m[4], top + m[1] * x + m[3] * y + m[5]];
  };
  h.mouse = (type, [x, y], more = {}) => send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1, ...more });
  h.press = async (point) => {
    const at = await h.at(point);
    await h.mouse("mousePressed", at);
    await h.mouse("mouseReleased", at);
    await h.still();
  };
  h.dragTo = async (from, to) => {
    const [a, b] = [await h.at(from), await h.at(to)];
    await h.mouse("mousePressed", a);
    for (let i = 1; i <= 5; i += 1) await h.mouse("mouseMoved", [a[0] + ((b[0] - a[0]) * i) / 5, a[1] + ((b[1] - a[1]) * i) / 5]);
    return async () => {
      await h.mouse("mouseReleased", b);
      await h.still();
    };
  };
  h.wheel = async (point, deltaY) => {
    const [x, y] = await h.at(point);
    await send("Input.dispatchMouseEvent", { type: "mouseWheel", x, y, deltaX: 0, deltaY });
    await sleep(150);
  };
  h.touch = (type, points) => send("Input.dispatchTouchEvent", { type, touchPoints: points.map(([x, y], id) => ({ x, y, id })) });
  h.tap = async (point) => {
    await h.touch("touchStart", [await h.at(point)]);
    await h.touch("touchEnd", []);
    await h.still();
  };
  h.key = async (key, shift = false) => {
    const code = { key, code: key === " " ? "Space" : key, windowsVirtualKeyCode: KEYS[key] ?? key.toUpperCase().charCodeAt(0), modifiers: shift ? 8 : 0 };
    const text = key === "Enter" ? "\r" : key.length === 1 ? key : undefined;
    await send("Input.dispatchKeyEvent", { type: text ? "keyDown" : "rawKeyDown", text, ...code });
    await send("Input.dispatchKeyEvent", { type: "keyUp", ...code });
  };
  // Moves the cross to a point of the page with the arrow keys, in large and small steps, and presses Enter there.
  h.walk = async (point) => {
    if (!h.cross) { // the first Enter shows the cross in the middle
      await h.key("Enter");
      h.cross = await run(`(() => { const c = ${h.id("view")}, b = c.getBoundingClientRect(); return [b.left + c.clientLeft + c.clientWidth / 2, b.top + c.clientTop + c.clientHeight / 2]; })()`);
    }
    const to = await h.at(point);
    for (const [i, less, more] of [[0, "ArrowLeft", "ArrowRight"], [1, "ArrowUp", "ArrowDown"]]) {
      const way = Math.round(to[i] - h.cross[i]);
      for (let n = 0; n < Math.floor(Math.abs(way) / 10); n += 1) await h.key(way < 0 ? less : more);
      for (let n = 0; n < Math.abs(way) % 10; n += 1) await h.key(way < 0 ? less : more, true);
      h.cross[i] += way;
    }
    await h.key("Enter");
    await h.still();
  };
  // Presses Tab until the thing that `test` describes has the focus.
  h.tabTo = async (test, back = false) => {
    for (let i = 0; i < 80; i += 1) {
      if (await run(`((e) => ${test})(document.activeElement)`)) return;
      await h.key("Tab", back);
    }
    throw new Error(`Tab does not reach ${test}`);
  };
  // The color of the drawing's picture at a point: [red, green, blue].
  h.color = async (point) => {
    const at = await h.at(point);
    return run(`(() => { const c = ${h.id("view")}, b = c.getBoundingClientRect(), k = c.width / c.clientWidth; return [...c.getContext("2d").getImageData((${at[0]} - b.left - c.clientLeft) * k, (${at[1]} - b.top - c.clientTop) * k, 1, 1).data].slice(0, 3); })()`);
  };
  h.rows = () => run(`[...document.querySelectorAll("#list .row")].map((b) => b.innerText.replace(/\\s+/g, " ").trim())`);
  h.wide = () => run("document.documentElement.scrollWidth - document.documentElement.clientWidth");
  h.save = async (name = h.as()) => {
    await rm(join(out, name), { force: true }); // the browser writes over an older one
    await h.click("save-work");
    return JSON.parse(await h.downloaded(name));
  };

  // No request after the page was loaded, none to another site before, nothing blocked, no error.
  h.quiet = async () => {
    assert.deepEqual(requests.slice(loaded), [], "no request after the page is loaded");
    assert.ok(requests.every((r) => /^GET \/pdf2sc\/[\w.-]*(\?v=[\w.-]+)? 0$/.test(r)), requests.join("\n"));
    const urls = events.filter((e) => e.method === "Network.requestWillBeSent").map((e) => e.params.request.url);
    assert.deepEqual(urls.filter((u) => !u.startsWith(site.url) && !u.startsWith("blob:")), []);
    assert.deepEqual(await run("window.blocked"), []);
    const bad = events.filter((e) => e.method === "Runtime.exceptionThrown" || (e.method === "Log.entryAdded" && e.params.entry.level === "error"));
    assert.deepEqual(bad.map((e) => j(e.params).slice(0, 500)), []);
  };
  h.end = async (e) => {
    if (e) await h.picture("failed").catch(() => {});
    site.close();
    await page.close();
  };

  await send("Page.addScriptToEvaluateOnNewDocument", {
    source: "window.blocked = []; document.addEventListener('securitypolicyviolation', (e) => window.blocked.push(e.violatedDirective + ' ' + e.blockedURI));",
  });
  // The steps by hand are closed at first (make.js). Most tests are about them, and find them open.
  if (!closed) {
    await send("Page.addScriptToEvaluateOnNewDocument", {
      source: "document.addEventListener('DOMContentLoaded', () => Object.defineProperty(document.getElementById('all-steps') ?? {}, 'open', { get: () => true, set() {} }));",
    });
  }
  await h.size(width, height, scale, mobile);
  h.load = async () => {
    await send("Page.navigate", { url: site.url });
    await until(`!!${h.id("status")}`);
    await h.says("Ready.");
    // The browser itself asks for the icon, on a busy computer only after the page is ready.
    for (let i = 0; i < 50 && !requests.some((r) => r.includes("/icon.svg")); i += 1) await sleep(100);
    loaded = requests.length;
  };
  await h.load();
  return h;
}

// Nothing sticks out to the side, and what one presses is as large as a finger (44 px).
export async function fits(h, where) {
  assert.ok((await h.wide()) <= 0, `${where}: the page is ${await h.wide()} px too wide`);
  const small = await h.run(`[...document.querySelectorAll("button, select, input:not(.covered), summary, .choice")].filter((e) => e.checkVisibility() && !e.closest(".choice > *") && !(e.matches("input") && e.closest(".choice"))).filter((e) => e.getBoundingClientRect().height < 43.5 || e.getBoundingClientRect().width < 43.5).map((e) => e.id || e.textContent)`);
  assert.deepEqual(small, [], `${where}: too small for a finger`);
}

// Runs a test with a page of its own, and closes the page however it ends. With a name on the command
// line, only that test runs (all.mjs runs them side by side); pictures go to a folder of each test.
export async function test(name, options, body) {
  if (process.argv[5] && process.argv[5] !== name) return;
  const h = await begin(name, options);
  try {
    await body(h);
    await h.quiet();
    await h.end();
    console.log(`${name}: ok`);
  } catch (e) {
    await h.end(e);
    throw e;
  }
}
