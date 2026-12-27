// "Send a drawing" as it stands on our page (send.html): it says that it is not open, and nothing can be sent. The page
// that can send is tested in send/test. Usage: node web/tests/send.mjs <built page> <folder> [chrome]
// Original code, no packages.

import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { open, serve, sleep } from "./chrome.mjs";

const [dir, out, chrome = "google-chrome"] = process.argv.slice(2);
const folder = resolve(out, "send");
await mkdir(folder, { recursive: true });
const html = await readFile(join(dir, "send.html"), "utf8");
assert.doesNotMatch(html, /<script|<button type="submit"/);
assert.match(html, /default-src 'none'; style-src 'self'; img-src 'self'; form-action 'none'/, "the page may ask nothing");
assert.match(html, /only for the maintainer of pdf2sc\. They are never published and never given to an AI, also when the drawing is public/);
assert.match(html, /never given to an outside AI service/);
assert.doesNotMatch(await readFile(join(dir, "index.html"), "utf8"), /send\.html/, "no link to it until it is open");

const log = [];
const site = await serve(dir, log);
const page = await open(chrome, folder);
try {
  for (const width of [320, 390, 1280]) {
    await page.send("Emulation.setDeviceMetricsOverride", { width, height: 844, deviceScaleFactor: 1, mobile: width < 1000 });
    await page.send("Page.navigate", { url: `${site.url}send.html` });
    await page.until(`document.readyState === "complete" && location.pathname.endsWith("send.html")`);
    await sleep(200);
    assert.match(await page.run("document.body.innerText"), /Not open yet/);
    assert.equal(await page.run(`[...document.querySelectorAll("input, textarea, button")].filter((e) => !e.matches(":disabled") && e.offsetParent).length`), 0, "nothing can be filled in or pressed");
    assert.ok(await page.run("document.documentElement.scrollWidth <= innerWidth"), `it fits in ${width} pixels`);
    const { data } = await page.send("Page.captureScreenshot", { format: "png", captureBeyondViewport: true });
    await writeFile(join(folder, `${width}.png`), Buffer.from(data, "base64"));
  }
  assert.ok(log.every((line) => /^GET \/pdf2sc\/(send\.html|style\.css|icon\.svg)(\?\S*)? 0$/.test(line)), log.join("\n"));
} finally {
  await page.close();
  site.close();
}
console.log("send: not open, and nothing can be sent");
