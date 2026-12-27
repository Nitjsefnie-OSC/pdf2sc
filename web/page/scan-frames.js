// Tolerance frames on a scan (#111): white cells of one height side by side, their symbol told from its shape (symbols.js), and
// their letters read cell by cell, so that no post becomes a letter and no symbol is lost. What is not clear gets a "?":
// a frame has no line of the drawing that could check it. Cells as white areas inside of ink are a textbook method; the
// form of a frame: ASME Y14.5 and ISO 1101. Original code.

import { arrowsOn } from "./scan-arrows.js";
import { readRow, UNKNOWN } from "./scan-letters.js";
import { chainsOf, thinned } from "./scan-thin.js";
import { symbolLike } from "./symbols.js";

const SURE = 0.8; // of the text recognition: below it a cell of a frame gets a "?"
const MOST_CELLS = 8;
const [LOW, HIGH] = [1.15, 3.4]; // so many times as high as its letters is a cell
// A comma without a digit before it is a point that was misread: nobody writes ,010.
const TOLERANCE = /^S?Ø? ?(?:0|\d+[.,]\d+|\.\d+)(?: ?[ⒺⒻⓁⓂⓅⓈⓉⓊ])*$/;
const DATUM = /^[A-HJ-NPR-Z](?:-[A-HJ-NPR-Z])?(?: ?[ⓁⓂⓈ])?$/; // I, O and Q are not used as datums

// The white areas that are a box with four straight sides: [{x0, y0, x1, y1}] of their white pixels. For letters from `small` to `cap` pixels high.
function boxesIn({ w, h, b }, small, cap) {
  const [least, high, wide] = [LOW * small, HIGH * cap, 14 * cap];
  const seen = new Uint8Array(w * h);
  const out = [];
  for (let start = w + 1; start < b.length; start += 1) {
    // The upper left corner of a box: white under ink and right of ink.
    if (b[start] || seen[start] || !b[start - 1] || !b[start - w]) continue;
    const todo = [start];
    const own = [];
    seen[start] = 1;
    let [x0, y0, x1, y1, open] = [w, h, 0, 0, false];
    while (todo.length && !open) {
      const i = todo.pop();
      const x = i % w;
      const y = (i - x) / w;
      own.push(i);
      if (x < x0) x0 = x;
      if (x > x1) x1 = x;
      if (y < y0) y0 = y;
      if (y > y1) y1 = y;
      open = x === 0 || y === 0 || x === w - 1 || y === h - 1 || x1 - x0 > wide || y1 - y0 > high;
      if (!open) for (let n = 0; n < 4; n += 1) {
        const k = n === 0 ? i - 1 : n === 1 ? i + 1 : n === 2 ? i - w : i + w;
        if (seen[k] === 2) open = true;
        if (b[k] || seen[k]) continue;
        seen[k] = 1;
        todo.push(k);
      }
    }
    if (open) for (const i of [...own, ...todo]) seen[i] = 2; // a part of the paper: what comes to it is open too
    if (open || y1 - y0 < least || x1 - x0 < 0.8 * small) continue;
    const mine = new Set(own);
    // A side can be uneven by a few pixels: a line that is not quite level has a step.
    const deep = Math.max(2, Math.round(0.03 * (y1 - y0)));
    const side = (n, at) => Array.from({ length: n }, (_, k) => k).filter((k) => Array.from({ length: deep + 1 }, (_, d) => at(k, d)).some((i) => mine.has(i))).length > 0.86 * n;
    const [wide1, high1] = [x1 - x0 + 1, y1 - y0 + 1];
    if (side(wide1, (k, d) => (y0 + d) * w + x0 + k) && side(wide1, (k, d) => (y1 - d) * w + x0 + k) && side(high1, (k, d) => (y0 + k) * w + x0 + d) && side(high1, (k, d) => (y0 + k) * w + x1 - d)) out.push({ x0, y0, x1, y1 });
  }
  return out;
}

// Boxes of one height side by side, with only a line between them.
function rowsOf(boxes) {
  const left = new Set(boxes);
  const out = [];
  for (const a of [...boxes].sort((p, q) => p.x0 - q.x0)) {
    if (!left.delete(a)) continue;
    const row = [a];
    const high = a.y1 - a.y0;
    for (let next = a; next;) {
      const last = row.at(-1);
      next = [...left].find((o) => Math.abs(o.y0 - last.y0) <= 0.06 * high && Math.abs(o.y1 - last.y1) <= 0.06 * high && o.x0 > last.x1 && o.x0 - last.x1 < 0.2 * high);
      if (next) {
        left.delete(next);
        row.push(next);
      }
    }
    if (row.length > 1 && row.length <= MOST_CELLS) out.push(row);
  }
  return out;
}

// Do the upper and the lower line go on beside the first or the last of these cells? Then one more stands there that was not
// found as a box, for a letter touches its side or a line runs through it.
function goesOn({ w, h, b }, cells, cap) {
  const [a, z] = [cells[0], cells.at(-1)];
  const by = Math.max(3, Math.round(0.2 * cap));
  const inked = (x, y) => x >= 0 && x < w && Array.from({ length: 2 * by + 1 }, (_, i) => y - by + i).some((v) => v >= 0 && v < h && b[v * w + x]);
  const both = (x) => inked(x, a.y0 - 1) && inked(x, a.y1 + 1);
  const steps = Array.from({ length: 6 }, (_, i) => Math.round((0.35 + 0.08 * i) * cap));
  return steps.every((d) => both(z.x1 + d)) || steps.every((d) => both(a.x0 - d));
}

const within = (p, c) => p.x0 >= c.x0 && p.x1 <= c.x1 && p.y0 >= c.y0 && p.y1 <= c.y1;

// Which symbol the ink in this cell is, "?" for something else, "" for nothing.
function symbolIn({ w: all, b }, id, items, cell) {
  if (!items.length) return "";
  const ids = new Set(items.map((p) => p.id));
  const [w, h] = [cell.x1 - cell.x0 + 5, cell.y1 - cell.y0 + 5];
  const ink = { w, h, b: new Uint8Array(w * h) };
  for (let y = cell.y0; y <= cell.y1; y += 1) for (let x = cell.x0; x <= cell.x1; x += 1) {
    if (b[y * all + x] && ids.has(id[y * all + x])) ink.b[(y - cell.y0 + 2) * w + x - cell.x0 + 2] = 1;
  }
  const sign = symbolLike(chainsOf(thinned(ink, () => true)).map(({ points }) => points.map(([x, y]) => [x, -y])));
  if (sign !== "⏤") return sign;
  const [{ x0, x1, y0, y1 }] = items;
  return items.length === 1 && x1 - x0 > 0.4 * h && Math.abs((y0 + y1) / 2 - (cell.y0 + cell.y1) / 2) < 0.15 * h ? sign : "?";
}

const clear = (row) => !row.doubts.length && !row.notes.length && row.sure >= SURE && !row.text.includes(UNKNOWN);
const around = (items) => ({ x0: Math.min(...items.map((p) => p.x0)), y0: Math.min(...items.map((p) => p.y0)), x1: Math.max(...items.map((p) => p.x1)), y1: Math.max(...items.map((p) => p.y1)) });

// Is a side of these cells a dimension line, with an arrow that ends at a post or a corner? In a chain of sizes the edge of the part,
// the dimension line and the extension lines close a white box round each number.
function dimensioned(ink, cells, cap) {
  const { x0, y0, x1, y1 } = around(cells);
  const posts = [x0 - 1, ...cells.map((c) => c.x1 + 1)];
  const sides = [
    ...[y0 - 1, y1 + 1].map((y) => ({ line: { a: [x0 - 1, y], b: [x1 + 1, y] }, i: 0, stops: posts })),
    ...posts.map((x) => ({ line: { a: [x, y0 - 1], b: [x, y1 + 1] }, i: 1, stops: [y0 - 1, y1 + 1] })),
  ];
  return sides.some(({ line, i, stops }) => arrowsOn(ink, [line], [], cap).some(({ tip }) => stops.some((s) => Math.abs(tip[i] - s) < 0.4 * cap)));
}

// {frames, taken}: each frame {cells, texts}, a text for each cell, and the ids of all ink that is read here. A frame is a
// row of boxes with a known symbol in the first one. Without one it is a frame only when a sign stands there that is no letter
// and no number, a tolerance in the second one, and no arrow at its sides: else it can be a chain of sizes or a table, and its
// ink stays for the reader of sizes. To lose a size is worse than to miss a frame. `heights`: of the letters on the sheet.
export function framesOn({ pic, ink }, { id, list }, heights, recognize) {
  const [frames, taken] = [[], new Set()];
  if (!heights.length) return { frames, taken };
  const small = list.filter((p) => p.n > 3 && p.y1 - p.y0 < HIGH * Math.max(...heights));
  for (const cells of rowsOf(boxesIn(ink, Math.min(...heights), Math.max(...heights)))) {
    const high = cells[0].y1 - cells[0].y0;
    const items = cells.map((c) => small.filter((p) => within(p, c)));
    if (items.some((i) => i.length > 40)) continue;
    // Of the letter heights of the sheet the one that the letters in this row have.
    const tall = items.slice(1).flat().map((p) => p.y1 - p.y0 + 1).filter((v) => v > 0.25 * high).sort((a, b) => a - b);
    const cap = heights.filter((v) => high >= LOW * v && high <= HIGH * v).sort((a, b) => Math.abs(a - tall[tall.length >> 1]) - Math.abs(b - tall[tall.length >> 1]))[0];
    if (!cap || !items[1].some((p) => p.y1 - p.y0 > 0.7 * cap)) continue;
    const read = (k) => (items[k].length ? readRow(pic, id, { items: items[k], up: false, framed: true, ...around(items[k]) }, cap, recognize) : null);
    const symbol = symbolIn(ink, id, items[0], cells[0]);
    const known = symbol !== "" && symbol !== "?";
    const second = read(1);
    if (!known && (symbol === "" || !/^S?Ø? ?\d*[.,]\d+/.test(second?.text ?? "") || /[\p{L}\d]/u.test(read(0)?.text ?? "") || dimensioned(ink, cells, cap))) continue;
    const texts = cells.map((_, k) => {
      if (k === 0) return known ? symbol : UNKNOWN;
      const row = k === 1 ? second : read(k);
      const text = row?.text ?? UNKNOWN;
      const good = row && clear(row) && (k === 1 ? TOLERANCE : DATUM).test(text);
      return good || text.includes(UNKNOWN) ? text : `${text}${UNKNOWN}`;
    });
    if (goesOn(ink, cells, cap)) texts[texts.length - 1] += UNKNOWN;
    frames.push({ cells, texts });
    for (const p of items.flat()) taken.add(p.id);
  }
  return { frames, taken };
}

// The frames for the reader of CAD pages, in pixels: {texts: [{text, at, width, height}], lines: [[a, b]]}.
export function asContent(frames) {
  const [texts, lines] = [[], []];
  for (const { cells, texts: said } of frames) {
    const [y0, y1] = [cells[0].y0 - 1, cells[0].y1 + 1];
    const cap = 0.45 * (y1 - y0); // as in most frames, so that the reader sees them all alike
    const posts = [cells[0].x0 - 1, ...cells.slice(1).map((c, i) => (c.x0 + cells[i].x1) / 2), cells.at(-1).x1 + 1];
    lines.push(...[y0, y1].map((y) => [[posts[0], y], [posts.at(-1), y]]), ...posts.map((x) => [[x, y0], [x, y1]]));
    const base = (y0 + y1 + cap) / 2;
    const room = 0.2 * cap;
    said.forEach((text, i) => texts.push({ text, at: [posts[i] + room, base], width: posts[i + 1] - posts[i] - 2 * room, height: cap }));
  }
  return { texts, lines };
}

// The scanned lines without those along the sides of the frames, which `asContent` gives exactly.
export function without(lines, frames, cap) {
  const by = 0.2 * cap;
  const boxes = frames.map(({ cells }) => around(cells));
  return lines.filter(({ a, b }) => !boxes.some(({ x0, y0, x1, y1 }) => [a, b].every(([x, y]) => x > x0 - by && x < x1 + by && y > y0 - by && y < y1 + by)));
}
