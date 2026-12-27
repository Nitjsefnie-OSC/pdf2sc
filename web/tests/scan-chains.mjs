// Chains of sizes and tables on a scan are no tolerance frames (#111): where the extension lines touch the part, the edge, the
// dimension line and two extension lines close a white box round each number. Every size has to be found, and no frame.
// Usage: node web/tests/scan-chains.mjs <built page> <folder> <chrome> <part: 0 to 3> [-v]. Original code, no packages.

import assert from "node:assert/strict";
import { pages } from "./files.mjs";
import { painter, readScan, recognizer } from "./scan-hands.mjs";

const part = Number(process.argv[5]);
const verbose = process.argv.includes("-v");
const MM = 72 / 25.4;
const recognize = await recognizer();
const { paint, file, end } = await painter(`scan-chains-${part}`);
const problems = [];

const line = (...p) => `${p.slice(0, 2).map((v) => v.toFixed(2)).join(" ")} m ${p.slice(2).map((v) => v.toFixed(2)).join(" ")} l S`;
const text = (t, x, y, size) => `BT /F1 ${size.toFixed(2)} Tf ${x.toFixed(2)} ${y.toFixed(2)} Td (${t}) Tj ET`;
const wide = (t, size) => 0.556 * size * [...t].length - (t.includes(".") ? 0.278 * size : 0);
const sheet = (drawn) => pages(1, drawn.join("\n"), { box: "0 0 595 420", resources: "/Font << /F1 4 0 R >>", more: ["<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"] });

// A plate with a chain right below its edge and the total below that. `said`: the sizes as they stand there; `of`: points of one;
// `apart`: between the edge and the dimension lines, `high`: of the letters, both in millimeters; `gap`: points between the part and the extension lines.
function chain({ said, total, of, apart, high, gap = 0 }) {
  const size = (high * MM) / 0.716;
  const [x0, edge] = [90, 230];
  const long = Number(total) * of;
  const out = ["0.7 w", `${x0} ${edge} ${long.toFixed(2)} 110 re S`];
  const across = (t, u, w, y) => {
    out.push(line(u, y, u + w, y));
    for (const [x, s] of [[u, 1], [u + w, -1]]) out.push(`${x.toFixed(2)} ${y.toFixed(2)} m ${(x + 7 * s).toFixed(2)} ${(y + 1.2).toFixed(2)} l ${(x + 7 * s).toFixed(2)} ${(y - 1.2).toFixed(2)} l f`);
    out.push(text(t, u + (w - wide(t, size)) / 2, y + 2.5, size));
  };
  let x = x0;
  const [first, second] = [edge - apart * MM, edge - 2 * apart * MM];
  for (const t of said) {
    across(t, x, Number(t) * of, first);
    if (x > x0) out.push(line(x, edge - gap, x, first - 4));
    x += Number(t) * of;
  }
  across(total, x0, long, second);
  for (const u of [x0, x0 + long]) out.push(line(u, edge - gap, u, second - 4));
  return sheet(out);
}

const CHAINS = [
  { name: "mm", said: ["25.5", "32.5", "20.5", "25.5"], total: "104", of: MM },
  { name: "mm, three", said: ["40.5", "30.2", "45.3"], total: "116", of: MM },
  { name: "inches", said: ["1.250", "1.125", "1.375"], total: "3.750", of: 72 },
  { name: "inches, no zero", said: [".875", "1.500", ".750", "1.250"], total: "4.375", of: 72 },
];
const scan = async (name, bytes, dpi) => {
  const pic = await paint(await file(`${name}.pdf`, bytes), "pdf", dpi);
  return readScan(pic, { width: (pic.w * 72) / dpi, height: (pic.h * 72) / dpi, unit: "pt" }, recognize, 0);
};
const framed = (got) => got.others.filter((o) => o.why === "frame").map((o) => o.text);

// Line spacing from 7 to 10 mm, letters from 2.3 to 3.6 mm, 200 and 300 dpi.
async function chains(one) {
  for (const dpi of [200, 300]) for (const [apart, high] of [[7, 2.3], [8, 3], [8.5, 2.5], [10, 3.6]]) {
    const what = `${one.name}, ${dpi} dpi, ${apart} mm apart, letters of ${high} mm`;
    const got = await scan("chain", chain({ ...one, apart, high }), dpi);
    const left = got.sizes.map((s) => s.value);
    const lost = [...one.said, one.total].filter((t) => {
      const i = left.indexOf(Number(t));
      if (i >= 0) left.splice(i, 1);
      return i < 0;
    });
    if (verbose) console.log(`${what}: lost ${lost.join(" ") || "none"}, frames ${framed(got).join("; ") || "none"}`);
    if (lost.length) problems.push(`${what}: lost ${lost.join(", ")}; read ${got.sizes.map((s) => s.text).join(", ")}`);
    if (framed(got).length) problems.push(`${what}: a frame ${framed(got).join("; ")}`);
  }
}

// A hole table: what stands in its first column stays readable, and no row of it is a tolerance.
async function table() {
  const rows = [["A3", "12.5", "30.5"], ["A2", "42.5", "18.2"], ["B4", "64.5", "30.5"], ["B2", "88.2", "18.2"]];
  const out = ["0.7 w", "90 260 200 100 re S", ...[0, 1, 2, 3, 4].map((i) => line(330, 340 - 20 * i, 490, 340 - 20 * i)), ...[330, 370, 430, 490].map((x) => line(x, 260, x, 340))];
  rows.forEach((row, i) => row.forEach((t, k) => out.push(text(t, [338, 382, 442][k], 326 - 20 * i, 11))));
  for (const dpi of [200, 300]) {
    const got = await scan("table", sheet(out), dpi);
    const all = [...got.others, ...got.sizes].map((o) => o.text);
    if (verbose) console.log(`table, ${dpi} dpi: ${all.join("; ")}`);
    if (got.others.some((o) => o.why === "frame" && /\?|not read/.test(o.text))) problems.push(`table, ${dpi} dpi: a tolerance ${framed(got).join("; ")}`);
    for (const [label] of rows) if (!all.some((t) => t?.includes(label))) problems.push(`table, ${dpi} dpi: ${label} is lost: ${all.join("; ")}`);
  }
}

try {
  await chains(CHAINS[part]);
  if (part === 0) await table();
} finally {
  await end();
}
assert.deepEqual(problems, []);
console.log(`Chains of sizes on a scan, part ${part}: ok`);
process.exit(0); // the core keeps a handle open
