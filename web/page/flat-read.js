// Reads the numbers beside a flat outline and joins each to the dimension line that it stands at (#31). The scale is the one
// that most numbers and lines agree on; nobody sets it. A number that does not fit its line is never made to fit: all
// readings stay, and what the page does with them is decided in flat-state.js. Original code.

import { distance } from "./geometry.js";
import { alike } from "./scan-doubt.js";
import { readRow, UNKNOWN } from "./scan-letters.js";
import { inkOf, pieces } from "./scan-picture.js";
import { wordsOf } from "./scan-words.js";

const DEPTHS = [0, 12, 21, 32]; // the letters are read at several depths of grey
const NUMBER = /^\d{1,5}(\.\d{1,4})?$/;

// How far a number may be from what its line measures: the picture's pixels, and a little for its stretch.
export const SLIP = { pixels: 1.2, share: 0.004, degrees: 0.5 };
export const fitsLine = (value, mark, perUnit) => (mark.kind === "angle"
  ? Math.abs(value - mark.long) <= SLIP.degrees
  : Math.abs(value * perUnit - mark.long) <= Math.max(SLIP.pixels, SLIP.share * mark.long));

// What a row of letters says as a number: {number, angle, joined}, or null. `joined`: two digits stood apart.
function numberIn(text) {
  const plain = text.replace(/,/g, ".").replace(/\s*°$/, "°");
  const angle = plain.endsWith("°");
  const bare = angle ? plain.slice(0, -1) : plain;
  if (NUMBER.test(bare)) return [{ number: bare, angle, sure: true }];
  const parts = bare.split(" ");
  if (parts.length !== 2 || !parts.every((p) => /^\d+$/.test(p))) return [];
  return [parts.join(""), parts.join(".")].filter((n) => NUMBER.test(n)).map((number) => ({ number, angle, sure: false }));
}

// A little blurred: the recognition reads thin letters better when they are soft.
function soft({ w, h, g }) {
  const out = g.slice();
  for (let y = 1; y < h - 1; y += 1) for (let x = 1; x < w - 1; x += 1) {
    const i = y * w + x;
    if (g[i - 1] + g[i + 1] + g[i - w] + g[i + w] + g[i] === 1275) continue;
    out[i] = (4 * g[i] + 2 * (g[i - 1] + g[i + 1] + g[i - w] + g[i + w]) + g[i - w - 1] + g[i - w + 1] + g[i + w - 1] + g[i + w + 1]) / 16;
  }
  return { w, h, g: out };
}

// The texts of the picture: {box, readings: Map(number -> times seen), maybe: Set(number), angle, texts, up}.
export function numbersOf(first, below, cap, recognize) {
  const out = [];
  const blurred = soft(first);
  for (const [letters, more] of [...DEPTHS.map((d) => [first, d]), [blurred, 12], [blurred, 32]]) {
    const { id, list } = pieces(inkOf(letters, Math.min(240, below + more)));
    for (const word of wordsOf(list, cap).words) {
      const tries = word.up ? [false, true] : [false];
      const row = tries.map((down) => readRow(letters, id, word, cap, recognize, down)).filter(Boolean).sort((a, b) => b.sure - a.sure)[0];
      const box = [word.x0, word.y0, word.x1, word.y1];
      const at = [(box[0] + box[2]) / 2, (box[1] + box[3]) / 2];
      let mine = out.find((o) => at[0] > o.box[0] && at[0] < o.box[2] && at[1] > o.box[1] && at[1] < o.box[3]);
      if (!mine) {
        mine = { box, up: word.up, readings: new Map(), maybe: new Set(), angle: 0, texts: [], size: word.items.length };
        out.push(mine);
      }
      mine.box = [Math.min(mine.box[0], box[0]), Math.min(mine.box[1], box[1]), Math.max(mine.box[2], box[2]), Math.max(mine.box[3], box[3])];
      if (!row) continue;
      mine.texts.push(row.text.replaceAll(UNKNOWN, "?"));
      for (const { number, angle, sure } of numberIn(row.text)) {
        if (angle) mine.angle += 1;
        if (sure) mine.readings.set(number, (mine.readings.get(number) ?? 0) + 1);
        else mine.maybe.add(number);
        const digits = [...number].flatMap((c, i) => (/\d/.test(c) ? [i] : []));
        for (const d of row.doubts) for (const o of d.others) if (digits[d.digit] !== undefined) mine.maybe.add(number.slice(0, digits[d.digit]) + o + number.slice(digits[d.digit] + 1));
      }
    }
  }
  return out;
}

const minus = (a, b) => [a[0] - b[0], a[1] - b[1]];

// How far a text stands from a dimension line; one behind its end is a little farther.
function away({ box }, mark) {
  const at = [(box[0] + box[2]) / 2, (box[1] + box[3]) / 2];
  const half = [(box[2] - box[0]) / 2, (box[3] - box[1]) / 2];
  if (mark.kind === "angle") {
    const d = distance(at, mark.corner);
    const turn = Math.atan2(at[1] - mark.corner[1], at[0] - mark.corner[0]) - mark.from;
    const inside = ((turn % (2 * Math.PI)) + 2 * Math.PI) % (2 * Math.PI) < mark.sweep;
    return Math.max(0, Math.abs(d - mark.radius) - Math.min(...half)) + (inside ? 0 : 4 * half[1]);
  }
  const long = distance(mark.a, mark.b);
  const way = minus(mark.b, mark.a).map((v) => v / long);
  const d = minus(at, mark.a);
  const reach = (x, y) => Math.abs(x) * half[0] + Math.abs(y) * half[1];
  const off = Math.abs(d[0] * way[1] - d[1] * way[0]) - reach(way[1], way[0]);
  const on = d[0] * way[0] + d[1] * way[1];
  const over = Math.max(-on, on - long, 0) - (on < 0 || on > long ? reach(...way) : 0);
  return Math.max(0, off) + 0.7 * Math.max(0, over);
}

const middle = (list) => [...list].sort((a, b) => a - b)[list.length >> 1];

// The pixels for one unit of the drawing that most lines and numbers agree on: {perUnit, fit, of}, or null.
function scaleOf(pairs) {
  const all = pairs.filter(({ mark }) => mark.kind === "length").flatMap(({ mark, text }) => [...text.readings.keys()].filter((n) => Number(n) > 0).map((n) => ({ mark, text, value: Number(n), by: mark.long / Number(n) })));
  let best = { n: 0, long: 0 };
  for (const { by } of all) {
    const fit = all.filter((p) => fitsLine(p.value, p.mark, by));
    const n = Math.min(new Set(fit.map((p) => p.mark)).size, new Set(fit.map((p) => p.text)).size);
    const long = fit.reduce((s, p) => s + p.mark.long, 0);
    if (n > best.n || (n === best.n && long > best.long)) best = { n, long, fit };
  }
  const of = new Set(all.map((p) => p.mark)).size;
  // Three that agree by chance are not likely; two are.
  if (best.n < 3 || best.n < 0.5 * of) return null;
  const by = middle(best.fit.map((p) => p.by));
  const good = best.fit.filter((p) => fitsLine(p.value, p.mark, by));
  const perUnit = good.reduce((s, p) => s + p.mark.long * p.value, 0) / good.reduce((s, p) => s + p.value ** 2, 0);
  return { perUnit, fit: best.n, of };
}

// {scale, joined: Map(mark -> text), loose: texts that stand at no line}. `marks` have `long`: pixels or degrees.
export function joinNumbers(marks, texts, cap) {
  const numbers = texts.filter((t) => t.readings.size || t.maybe.size);
  const pairs = marks.flatMap((mark) => numbers.filter((t) => (mark.kind === "angle") === t.angle > 0).map((text) => ({ mark, text, far: away(text, mark) })));
  const scale = scaleOf(pairs.filter(({ far }) => far < 1.5 * cap));
  const rated = pairs.map((p) => {
    const fits = (n) => (p.mark.kind === "angle" || scale) && fitsLine(Number(n), p.mark, scale?.perUnit);
    const seen = [...p.text.readings.keys()].some(fits);
    const near = seen || [...p.text.maybe].some(fits) || [...p.text.readings.keys()].flatMap(alike).some(fits);
    return { ...p, seen, near, cost: p.far + (seen ? 0 : near ? 0.6 * cap : 1.5 * cap) };
  }).filter(({ far, seen, near }) => far < (seen ? 3.5 : near ? 2 : 1.2) * cap).sort((a, b) => a.cost - b.cost);
  const joined = new Map();
  const taken = new Set();
  for (const { mark, text } of rated) {
    if (joined.has(mark) || taken.has(text)) continue;
    joined.set(mark, text);
    taken.add(text);
  }
  return { scale, joined, loose: texts.filter((t) => !taken.has(t)) };
}

// The readings of a text at its line, the likely ones first: [{text, value, seen, like, fits}].
export function readingsOf(text, mark, perUnit) {
  const all = new Map();
  // `like`: only so much alike that it could be meant; nothing in the picture speaks for it.
  const put = (n, seen, like = false) => {
    const value = Number(n);
    if (!(value > 0) || all.has(n)) return;
    all.set(n, { text: mark.kind === "angle" ? `${n}°` : n, value, seen, like, fits: fitsLine(value, mark, perUnit) });
  };
  for (const [n, times] of [...text.readings].sort((a, b) => b[1] - a[1])) put(n, times);
  for (const n of text.maybe) put(n, 0);
  for (const n of [...text.readings.keys()].flatMap(alike)) if (fitsLine(Number(n), mark, perUnit)) put(n, 0, true);
  return [...all.values()];
}
