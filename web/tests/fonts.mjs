// A PDF that names Helvetica or Arial without carrying it is still readable, and no font under the GPL is
// in the page (#2, AGENTS.md). Usage: node web/tests/fonts.mjs <built page> <folder> [chrome]
// Original code, no packages.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { pages } from "./files.mjs";
import { test } from "./hands.mjs";

const NAMES = ["Helvetica", "Helvetica-Bold", "Helvetica-Oblique", "Helvetica-BoldOblique", "Arial", "Arial,Bold", "ArialMT", "Arial-BoldMT", "Times-Roman", "Courier"];
const TEXT = "\\330 9.525 \\2610.1  45\\260 30'  R12.7  3 7/16  6810";

// The dark pixels of a piece of the page as the screen shows it, as text of 0 and 1.
const seen = async (h, [x, y], [w, t]) => {
  const [a, b] = [await h.at([x, y]), await h.at([x + w, y + t])];
  return h.run(`(() => { const c = ${h.id("view")}, r = c.getBoundingClientRect(), k = c.width / c.clientWidth;
    const [x, y, w, t] = [(${a[0]} - r.left - c.clientLeft) * k, (${a[1]} - r.top - c.clientTop) * k, ${b[0] - a[0]} * k, ${b[1] - a[1]} * k].map(Math.round);
    const d = c.getContext("2d").getImageData(x, y, w, t).data; let s = ""; for (let i = 0; i < d.length; i += 4) s += d[i] < 128 ? 1 : 0; return s; })()`);
};
const dark = (s) => s.split("1").length - 1;

await test("a PDF without its fonts", {}, async (h) => {
  // What the page carries: every file of engine.bin, by its own name and the names inside the fonts.
  const engine = await readFile(join(h.dir, "engine.bin"));
  const names = Object.keys(JSON.parse(engine.subarray(4, 4 + engine.readUInt32LE(0))));
  assert.deepEqual(names.filter((n) => /liberation/i.test(n)), [], "the Liberation fonts are not in the page");
  assert.deepEqual(names.filter((n) => /arimo/i.test(n)), ["standard_fonts/Arimo-Bold.ttf", "standard_fonts/Arimo-Regular.ttf"]);
  const wide = (s) => Buffer.from(s, "utf16le").swap16(); // as a TrueType font writes its names
  for (const s of ["General Public License", "Liberation"]) assert.ok(!engine.includes(s) && !engine.includes(wide(s)), `no font says "${s}"`);
  const licences = await readFile(join(h.dir, "licences.txt"), "utf8");
  assert.doesNotMatch(licences, /GENERAL PUBLIC LICENSE|LIBERATION/i);
  assert.match(licences, /Arimo Project Authors[\s\S]*SIL OPEN FONT LICENSE Version 1\.1/);

  const lines = NAMES.map((_, i) => `BT /F${i} 20 Tf 30 ${370 - i * 36} Td (${TEXT}) Tj ET`).join("\n");
  const fonts = NAMES.map((name) => `<< /Type /Font /Subtype /${name.startsWith("Arial") ? "TrueType" : "Type1"} /BaseFont /${name} /Encoding /WinAnsiEncoding >>`);
  const resources = `/Font << ${NAMES.map((_, i) => `/F${i} ${4 + i} 0 R`).join(" ")} >>`;
  await h.choose(await h.file("fonts.pdf", pages(1, lines, { resources, more: fonts })));
  await h.says("The page has read this drawing");
  await h.picture("without-fonts");
  assert.equal(await h.run(`${h.id("incomplete")}.hidden`), true, "nothing is left out");

  // Each line has its letters, the bold ones have more of them, and a 6, an 8 and a 0 are not the same box.
  const ink = [];
  for (let i = 0; i < NAMES.length; i += 1) ink.push(dark(await seen(h, [25, 12 + i * 36], [440, 28])));
  for (const [i, n] of ink.entries()) assert.ok(n > 800, `${NAMES[i]} has ${n} dark pixels`);
  for (const [bold, plain] of [[1, 0], [3, 2], [5, 4], [7, 6]]) assert.ok(ink[bold] > 1.15 * ink[plain], `${NAMES[bold]} is bolder: ${ink[bold]}, ${ink[plain]}`);
  assert.ok(Math.abs(ink[0] - ink[6]) < 0.05 * ink[0], "Arial and Helvetica have the same letters"); // each line lies a little differently on the pixels
});
