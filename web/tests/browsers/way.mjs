// The way of a person through the page in Firefox and in WebKit, the engine of Safari (#130), at the size of a desktop and of
// a phone: open a drawing, read, confirm, save, open it again; and a scan. The small tests run in Chrome only (all.mjs).
// The saved file has to be the one that format/examples has for this drawing, so each engine reads the same sizes.
// No window opens. Playwright (Apache-2.0) drives the browsers, in the version that package.json here names.
// Usage: node web/tests/browsers/way.mjs <built page> <folder for pictures and files> <firefox|webkit>... Original code.

import assert from "node:assert/strict";
import { mkdir, readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import * as playwright from "playwright";
import { read } from "../../../format/check.js";
import { serve } from "../chrome.mjs";

const [dir, out, ...engines] = process.argv.slice(2);
assert.ok(engines.length && engines.every((e) => ["firefox", "webkit"].includes(e)), "which browser: firefox or webkit");
const root = (name) => fileURLToPath(new URL(`../../../${name}`, import.meta.url));
const json = async (path) => JSON.parse(await readFile(path, "utf8"));
const schemas = { 1: await json(root("format/pdf2sc-1.schema.json")), 2: await json(root("format/pdf2sc-2.schema.json")) };
const SHEET = root("tests/drawings/15-shop-sheet.pdf");
const SCAN = "v-jaw.png"; // of tests/public; Chrome reads 8 of its 16 sizes right (public.mjs)
// Playwright's Firefox knows fingers, but not the narrow window of a phone that zooms a page out: only its size.
const SIZES = {
  desktop: () => ({ viewport: { width: 1280, height: 900 } }),
  phone: (engine) => ({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, hasTouch: true, ...(engine === "webkit" ? { isMobile: true } : {}) }),
};

// A page with the hands of a person: a press waits until the thing is seen, stands still and is not covered.
async function person(browser, engine, size, site) {
  const context = await browser.newContext({ ...SIZES[size](engine), acceptDownloads: true });
  const page = await context.newPage();
  page.setDefaultTimeout(30_000);
  const wrong = [];
  page.on("pageerror", (e) => wrong.push(`error: ${e.message}`));
  page.on("console", (m) => m.type() === "error" && wrong.push(`console: ${m.text()}`));
  await page.addInitScript(() => {
    window.blocked = [];
    document.addEventListener("securitypolicyviolation", (e) => window.blocked.push(`${e.violatedDirective} ${e.blockedURI}`));
  });
  const press = (what) => (size === "phone" ? page.locator(what).tap() : page.locator(what).click());
  const says = (text, timeout) => page.waitForFunction((t) => document.getElementById("status").textContent.includes(t), text, { timeout });
  const text = (id) => page.locator(`#${id}`).textContent();
  const h = {
    page, press, says, text,
    rows: () => page.locator("#list .row").evaluateAll((all) => all.map((b) => b.innerText.replace(/\s+/g, " ").trim())),
    start: async () => {
      if (page.url() !== "about:blank") await h.quiet(); // the list of what was blocked begins again with the page
      await page.goto(site.url);
      await says("Ready.");
    },
    open: async (...files) => {
      const asked = page.waitForEvent("filechooser");
      await press('label[for="file"]');
      await (await asked).setFiles(files);
      await page.waitForFunction(() => !document.getElementById("work").hidden && !document.getElementById("view").inert, null, { timeout: 130_000 });
    },
    save: async (button, name) => {
      const coming = page.waitForEvent("download");
      await press(button);
      const file = await coming;
      assert.equal(file.suggestedFilename(), name);
      const path = join(resolve(out), `${engine}-${size}-${name}`);
      await file.saveAs(path);
      return path;
    },
    // Before each picture in WebKit, Playwright puts an empty style into the page (inPagePrepareForScreenshots), and the
    // page's policy refuses it. This one for each picture is not the page's; every other one counts.
    picture: async (name) => {
      await page.waitForTimeout(1000); // until the drawing is sharp
      const before = wrong.length;
      const blocked = await page.evaluate(() => window.blocked.length);
      await page.screenshot({ path: join(out, `${engine}-${size}-${name}.png`) });
      const own = wrong.findIndex((w, i) => i >= before && w.startsWith("console: Refused to apply a stylesheet"));
      if (engine !== "webkit") return;
      if (own >= 0) wrong.splice(own, 1);
      await page.evaluate((n) => {
        const i = window.blocked.findIndex((b, k) => k >= n && b === "style-src-elem inline");
        if (i >= 0) window.blocked.splice(i, 1);
      }, blocked);
    },
    // Nothing sticks out to the side, and there is a drawing, not an empty field.
    looks: async (where) => {
      const { wide, ink } = await page.evaluate(() => {
        const c = document.getElementById("view");
        const { data } = c.getContext("2d").getImageData(0, 0, c.width, c.height);
        const e = document.documentElement;
        return { wide: e.scrollWidth - e.clientWidth, ink: data.filter((v, i) => i % 4 === 0 && v < 110).length };
      });
      assert.ok(wide <= 0, `${where}: the page is ${wide} px too wide`);
      assert.ok(ink > 300, `${where}: only ${ink} dark points on the drawing`);
    },
    quiet: async () => {
      assert.deepEqual(await page.evaluate(() => window.blocked), [], "nothing was blocked");
      assert.deepEqual(wrong, [], "no error in the page");
    },
  };
  return h;
}

// Without what is another one each time: the random key of a mark.
const plain = ({ drawing, dimensions, ...more }) => ({ ...more, drawing, dimensions: dimensions.map(({ key, ...d }) => d) });

async function sheet(h) {
  await h.start();
  await h.picture("1-start");
  await h.open(SHEET);
  // The part first (#189): this engine too makes the file, with the picture of the drawing in it.
  await h.page.waitForFunction(() => document.getElementById("make-said").textContent === "The part: 5 x 1.75 x 3 in");
  await h.picture("1-part");
  const part = await readFile(await h.save("#make-save", "15-shop-sheet.sc"));
  assert.ok(part.subarray(0, 2).toString() === "PK" && part.includes("Original drawing (does not change)") && part.includes("IHDR"));
  await h.press("#all-steps > summary");
  assert.match(await h.text("reading-text"), /sizes and notes read from the text of this PDF\. None is confirmed/);
  await h.looks("step 1");
  await h.press("#to-2");
  const n = (await h.rows()).length;
  await h.picture("2-read");
  await h.press("#confirm-all");
  await h.press("#ask-yes");
  // The page says so in the same moment in which it opens the first of the others: before that, the loop would find no form.
  await h.says("sizes confirmed");
  // The others open one after the other, and each needs a look.
  for (let i = 0; i < n && await h.page.locator("#dimension").isVisible(); i += 1) {
    assert.equal(await h.text("add"), "Yes, this is right");
    await h.press("#add");
  }
  const rows = await h.rows();
  assert.ok(rows.every((r) => !/not confirmed/.test(r)), rows.join("\n"));
  await h.looks("step 2");
  await h.picture("3-confirmed");
  await h.press("#to-3");
  assert.match(await h.text("summary"), new RegExp(`^${n} dimensions, none of them open\\.`));
  // The rules of the plugin run in this engine too (#152).
  await h.page.waitForFunction(() => document.getElementById("for-part").textContent.startsWith("The SolidCraft plugin can build this part."));
  await h.picture("4-save");
  const path = await h.save("#save-work", "15-shop-sheet.pdf2sc.json");
  const saved = read(await readFile(path), schemas);
  assert.equal(saved.problems, undefined);
  const work = await json(path);
  assert.ok(work.dimensions.every((d) => d.confirmed));
  assert.deepEqual(plain(work), plain(await json(root("format/examples/shop-sheet.pdf2sc.json"))), "the same file as from the other engines");

  // Another day: the drawing and the work together.
  await h.start();
  await h.open(SHEET, path);
  await h.press('[data-step="2"]');
  assert.deepEqual(await h.rows(), rows, "opened again, the same list");
  await h.quiet();
}

async function scan(h) {
  await h.start();
  await h.open(root(`tests/public/${SCAN}`));
  assert.match(await h.text("reading-text"), /sizes and notes read from this scan/);
  await h.looks("the scan");
  await h.press('[data-step="2"]');
  const rows = await h.rows();
  await h.picture("5-scan");
  const { sizes } = Object.values(await json(root("tests/public/truth.json"))).find((t) => t.file === SCAN);
  await h.press("#list .row >> nth=0");
  assert.equal(await h.page.locator("#doubt-piece canvas").isVisible(), true, "the number stands beside its piece of the picture");
  await h.press("#add");
  await h.press('[data-step="3"]');
  const path = await h.save("#save-sizes", "v-jaw.pdf2sc.json");
  const { dimensions } = await json(path);
  assert.equal(dimensions.length, rows.length);
  const right = sizes.filter((t) => dimensions.some((d) => d.value !== null && Math.abs(d.value - t.value) < 1e-6)).length;
  console.log(`  scan: ${dimensions.length} read, and ${right} of the ${sizes.length} sizes on the drawing are among them`);
  assert.ok(right >= 8, "fewer sizes than in Chrome");
  assert.equal(dimensions.filter((d) => d.confirmed).length, 1, "only the one that the person looked at");
  await h.quiet();
}

await mkdir(out, { recursive: true });
let failed = 0;
for (const engine of engines) {
  const browser = await playwright[engine].launch({ headless: true });
  console.log(`${engine} ${browser.version()}`);
  const site = await serve(resolve(dir), []);
  for (const [size, name, way] of [["desktop", "sheet", sheet], ["phone", "sheet", sheet], ["desktop", "scan", scan]]) {
    const h = await person(browser, engine, size, site);
    const from = Date.now();
    try {
      await way(h);
      console.log(`${engine}, ${size}, ${name}: ok, ${Math.round((Date.now() - from) / 1000)} s`);
    } catch (e) {
      failed += 1;
      await h.picture("failed").catch(() => {});
      console.log(`FAILED: ${engine}, ${size}, ${name}: ${e.stack}`);
    }
    await h.page.context().close();
  }
  site.close();
  await browser.close();
}
process.exit(failed ? 1 : 0);
