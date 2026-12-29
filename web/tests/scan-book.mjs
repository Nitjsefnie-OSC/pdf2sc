// A page of a book (#50, #134): the drawing is one picture, and the words around it are text. Its page number is no size of the
// drawing, so the picture is read as a scan. A sheet that says its sizes as text keeps them, also with a picture on it.
// Usage: node web/tests/scan-book.mjs <built page> <folder> [chrome]. Original code, no packages.

import assert from "node:assert/strict";
import { pages } from "./files.mjs";
import { begin } from "./hands.mjs";
import { painter } from "./scan-hands.mjs";

const FONT = "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>";
const text = (x, y, words) => `BT /F1 9 Tf ${x} ${y} Td (${words}) Tj ET`;
const { paint, end } = await painter("scan-book");
const plate = await paint(new URL("../../tests/drawings/01-plate.pdf", import.meta.url).pathname, "pdf", 300);
await end();
const image = [`/Type /XObject /Subtype /Image /Width ${plate.w} /Height ${plate.h} /ColorSpace /DeviceGray /BitsPerComponent 8`, Buffer.from(plate.g)];
// The sheet is `wide` points wide on a page of 900 x 1200.
const page = (wide, ...more) => pages(1, [`q ${wide} 0 0 ${(wide * plate.h) / plate.w} 30 450 cm /I Do Q`, ...more].join("\n"), {
  box: "0 0 900 1200", resources: "/Font << /F1 4 0 R >> /XObject << /I 5 0 R >>", more: [FONT, image],
});

// A second view as lines, whose size stands at its line.
const own = ["1 w 500 60 200 100 re S 500 200 m 700 200 l S 500 165 m 500 205 l S 700 165 m 700 205 l S",
  ...[[500, 9], [700, -9]].map(([x, d]) => `${x} 200 m ${x + d} 201.6 l ${x + d} 198.4 l f`), text(590, 204, "200")];

const h = await begin("scan-book");
const read = async (name, bytes) => {
  await h.load();
  await h.choose(await h.file(`${name}.pdf`, bytes));
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`, 130_000);
  const says = `${await h.text("reading-text")} ${await h.text("reading")}`;
  await h.run(`document.querySelector('[data-step="2"]').click()`);
  return { says, rows: await h.rows(), others: await h.run(`[...document.querySelectorAll("#others-list li, #others-list button")].map((e) => e.textContent)`) };
};
const SIZES = ["80 mm", "50 mm", "15 mm", "100 mm", "130 mm"];
const CAPTION = "A plate for the first lesson";
// `number`: the one of the page, near its foot. The other one stands beside the caption, far from each line too.
for (const [name, words] of [["number", [text(60, 420, CAPTION), text(440, 40, "17")]], ["caption", [text(60, 420, CAPTION)]], ["numbers", [text(60, 420, CAPTION), text(440, 40, "17"), text(700, 420, "4.2")]]]) {
  const { says, rows, others } = await read(name, page(840, ...words));
  assert.match(says, /sizes and notes read from this scan/, name);
  assert.doesNotMatch(says, /is not read/, `${name}: the picture was read`);
  for (const size of SIZES) assert.ok(rows.some((r) => r.includes(size)), `${name}, ${size}: ${rows.join("; ")}`);
  assert.ok(rows.every((r) => /Read from a scan, not confirmed/.test(r)), `${name}: ${rows.join("; ")}`);
  assert.ok(!rows.some((r) => /\b(17|4\.2) mm/.test(r)), `${name}: a number of the page is a size: ${rows.join("; ")}`);
  // Each text of the file stands in the list, and only once.
  for (const said of [CAPTION, ...(words.length > 1 ? ["17"] : [])]) assert.equal(others.filter((t) => t.includes(said)).length, 1, `${name}, ${said}: ${others.join("; ")}`);
  assert.ok(!others.some((t) => t !== CAPTION && /plate for|first ?lesson/.test(t)), `${name}: read twice: ${others.join("; ")}`);
}
// A picture beside a view whose sizes are text: they stay, and the page says that it did not read the picture.
const kept = await read("own", page(400, ...own, text(440, 40, "17")));
assert.match(kept.says, /read from the text of this PDF/);
assert.match(kept.says, /A picture covers \d+ % of this page\. What stands in it is not read\./);
assert.ok(kept.rows.some((r) => r.includes("200")), kept.rows.join("; "));
await h.end();
console.log("A page of a book: ok");
process.exit(0); // the core keeps a handle open
