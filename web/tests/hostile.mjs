// Files that are too large, broken or hostile (#2): each ends with a plain message, the page never hangs,
// and nothing is sent. Usage: node web/tests/hostile.mjs <built page> <folder> [chrome]
// Original code, no packages.

import assert from "node:assert/strict";
import { readFile, rm } from "node:fs/promises";
import { join } from "node:path";
import { pages, png } from "./files.mjs";
import { sleep, test } from "./hands.mjs";

const MB = 1024 * 1024;
const box = "0 0 m 300 200 l S";

await test("broken and hostile files", {}, async (h) => {
  const { run, choose, file, says, click } = h;
  const example = await readFile(join(h.dir, "example.pdf"));
  const refuse = async (name, bytes, message) => {
    const path = await file(name, bytes);
    await run(`${h.id("status")}.textContent = ""`);
    await choose(path);
    await says(message);
    assert.equal(await run(`${h.id("work")}.hidden && ${h.id("status")}.classList.contains("bad")`), true, `${name} is refused on the first screen`);
    await rm(path);
  };
  const large = Buffer.alloc(40 * MB, 0x20);
  example.copy(large);
  await refuse("large.pdf", large, "This file has 40 MB. The page opens up to 32 MB.");
  await h.picture("refused-40-mb");
  await refuse("empty.pdf", Buffer.alloc(0), "This file is empty.");
  await refuse("text.pdf", Buffer.from("hello"), "This is not a PDF, and no picture that the page knows.");
  await refuse("scan.tif", Buffer.from("II*\0abcdefgh", "latin1"), "This is a TIFF file.");
  await refuse("cut.pdf", example.subarray(0, 300), "This PDF is damaged");
  await refuse("noise.pdf", Buffer.concat([Buffer.from("%PDF-1.7\n"), Buffer.from(Array.from({ length: 5000 }, (_, i) => (i * 7919) % 251))]), "This PDF is damaged");
  await refuse("pages.pdf", pages(101, box), "This PDF has 101 pages. The page opens up to 100.");
  await refuse("wide.pdf", pages(1, box, { box: "0 0 900000 10" }), "a size that cannot be right");
  await refuse("bomb.png", png(60_000, 60_000, null), "too large: 60000 x 60000 pixels");
  await refuse("strip.png", png(100_001, 1, null), "too long: 100001 x 1 pixels"); // its work could not be saved
  await refuse("cut.png", png(100, 100, null), "This picture is damaged");
  await refuse("cut.jpg", Buffer.from([0xff, 0xd8, 0xff, 0xe0, 0, 4, 0, 0]), "This JPEG picture is damaged.");
  await refuse("work.json", Buffer.from('{"format": "pdf2sc-dimensions", "version": 9}'), "this is version 9 of the format");
  await refuse("other.json", Buffer.from('{"a": 1}'), "format: is missing");
  await refuse("<img src=x onerror=window.injected=1>.txt", Buffer.from("x"), "This is not a PDF");
  assert.equal(await run("window.injected"), undefined, "a file name stays text");

  // A picture inside a PDF that is far too large is left out, and the page says so.
  const image = ["/Type /XObject /Subtype /Image /Width 60000 /Height 60000 /ColorSpace /DeviceGray /BitsPerComponent 1", Buffer.from("x")];
  await choose(await file("inside.pdf", pages(1, `${box} q 300 0 0 300 0 0 cm /I Do Q`, { resources: "/XObject << /I 4 0 R >>", more: [image] })));
  await says("Turn the drawing upright");
  assert.equal(await run(`${h.id("incomplete")}.hidden`), false, "a missing part is not silent");

  // Scripts, links, forms and outside files of a PDF do nothing.
  const js = `/S /JavaScript /JS (app.alert\\(1\\); fetch\\("${h.site.url}stolen"\\);)`;
  await choose(await file("scripts.pdf", pages(2, box, {
    catalog: `/OpenAction << ${js} >> /AA << /WC << ${js} >> >> /Names << /JavaScript << /Names [(a) << ${js} >>] >> >>`,
    page: `/AA << /O << ${js} >> >> /Annots [<< /Type /Annot /Subtype /Link /Rect [0 0 600 400] /A << /S /URI /URI (${h.site.url}stolen) >> >>]`,
    more: [["/F (http://example.invalid/x) /FFilter /FlateDecode", Buffer.from("")]],
  })));
  await h.until(`!${h.id("pages")}.hidden`);
  await says("Turn the drawing upright");
  await h.press([100, 100]);
  assert.equal(await run("location.href"), h.site.url);

  // Another page of the PDF; with marks on the page, the person is asked first.
  const go = (n) => h.type("page", String(n));
  await go(2);
  await says("Turn the drawing upright");
  assert.equal(await run(`${h.id("page")}.value`), "2");
  await run(`document.querySelector('[name="unit"][value="mm"]').click()`);
  await click("set-scale");
  await h.press([50, 50]);
  await h.press([250, 50]);
  await h.type("distance", "20");
  await run(`${h.id("scale-form")}.requestSubmit()`);
  await go(1);
  await h.until(`${h.id("ask")}.open`);
  await click("ask-no");
  await sleep(200);
  assert.equal(await run(`${h.id("page")}.value`), "2");
});

await test("a page that is refused", {}, async (h) => {
  // Page 2 is too large. Its black square, far outside of page 1 when turned to its size, would show it.
  await h.choose(await h.file("two.pdf", pages(2, "0 0 m 300 200 l S 500 300 400 400 re f", { boxes: ["0 0 400 300", "0 0 30000 30000"] })));
  await h.says("Turn the drawing upright");
  await h.type("page", "2");
  await h.says("a size that cannot be right");
  assert.equal(await h.run(`${h.id("page")}.value`), "1");
  const clean = async (when) => {
    await sleep(900); // until the drawing is sharp
    assert.deepEqual(await h.color([200, 250]), [255, 255, 255], `${when}: the place is empty on page 1`);
    const line = await h.run(`(() => { const c = ${h.id("view")}, d = c.getContext("2d").getImageData(0, 0, c.width, c.height).data; let n = 0; for (let i = 0; i < d.length; i += 4) n += d[i] < 60; return n; })()`);
    assert.ok(line > 100, `${when}: the line of page 1 is there (${line} dark pixels)`);
  };
  for (const [at, by] of [[[200, 150], -200], [[200, 150], -200], [[200, 150], 300]]) {
    await h.wheel(at, by);
    await clean(`zoomed by ${by}`);
  }
  await h.picture("page-1-after-the-refusal");
});

await test("a drawing that never ends", {}, async (h) => {
  const { run, choose, file, says, click } = h;
  // A drawing that would take minutes, also on a fast computer: each line has thousands of dashes. The page stays awake, stops it, says so, and still works.
  const lines = Buffer.from(`[.05 .05] 0 d\n${Array.from({ length: 1000 }, (_, i) => `${i % 600} 0 m ${(i * 7) % 600} 400 l 9 w S\n`).join("").repeat(300)}`);
  const slow = await file("slow.pdf", pages(1, lines));
  await choose(slow);
  let longest = 0;
  const end = Date.now() + 150_000;
  const begun = Date.now();
  while (Date.now() < end && !(await h.text("status")).includes("takes too long")) {
    assert.ok(!(await h.text("status")).includes("Turn the drawing"), `this drawing is not hostile enough: it opened in ${Date.now() - begun} ms`);
    const before = Date.now();
    await run("new Promise((d) => setTimeout(d, 0))");
    longest = Math.max(longest, Date.now() - before);
    await sleep(100);
  }
  await says("takes too long to open, so the page stopped it");
  assert.ok(longest < 3000, `the page answers within ${longest} ms`);
  console.log(`  the page answered within ${longest} ms while it opened a hostile drawing`);
  await h.example();
});
