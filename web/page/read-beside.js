// What stands beside a size as a text of its own (#6): a tolerance or a count is taken when only one size is near;
// a word, a fit or a tolerance frame is told. None of it is dropped, and a size with such a neighbor has to be
// looked at by itself. The distances were chosen on our own drawings. Original code.

import { frames } from "./read-sheet.js";
import { markOf, together } from "./read-words.js";
import { parseTolerance } from "./values.js";

const dot = (a, b) => a[0] * b[0] + a[1] * b[1];

// The free space between two boxes in the direction of the letters: [along, across].
const space = (a, b) => [Math.max(0, a.x0 - b.x1, b.x0 - a.x1), Math.max(0, a.low - b.high, b.low - a.high)];

// How far a text stands from a size; 1 is the edge of what can belong to it.
function apart(o, r, mark) {
  if (dot(o.along, r.along) < 0.999) return Infinity;
  const em = Math.max(o.size, r.size);
  const [along, across] = space(o, r);
  if (mark) return along / (3 * em) + across / (1.5 * em);
  // Other words only when they stand right beside it, or right above or below.
  if (!across) return Math.abs(o.y - r.y) < 0.5 * em ? along / (1.2 * em) : Infinity;
  return along ? Infinity : across / (0.6 * em);
}

function heed({ main }, hint, by = 0.9) {
  main.sure *= by;
  main.look = true;
  main.hints.push(hint);
}

const TAKEN = "stands a little away from the number, and is taken as its";

function join(item, text, mark, unit) {
  const { main } = item;
  if (main.kind === "note") return heed(item, `Beside it stands ${text}.`);
  if (mark?.tolerance && !main.tolerance && main.value !== null) {
    const { tolerance } = parseTolerance(mark.tolerance, main.kind === "angle" ? "degree" : unit);
    if (tolerance) {
      main.tolerance = tolerance;
      return heed(item, `${text} ${TAKEN} tolerance.`);
    }
  }
  if (mark?.count && main.count === 1) {
    main.count = mark.count;
    return heed(item, `${text} ${TAKEN} number of times.`);
  }
  main.words = together(main.words, text);
  if (/\bREF\b/i.test(mark?.word ?? "")) main.reference = true;
  return heed(item, `Beside it stands ${text}. The page does not know what that means for this size.`);
}

export const textOf = (r) => [r.text, ...(r.limits ?? []), r.after, ...(r.beside ?? [])].filter(Boolean).join(" ");

// Changes the sizes in `items`, and in `others` the reason of each text that was used ("joined") or that is a
// tolerance without a size ("tolerance").
export function beside(items, others, near, unit) {
  for (const [o, why] of [...others]) {
    const text = textOf(o);
    const mark = markOf(text);
    // At the edge, in a table and so on only a tolerance, a count or a known word that stands right beside.
    const free = why === "note" || why === "tolerance";
    if (!free && !(mark && ["zone", "table", "title", "finish"].includes(why))) continue;
    const close = items.map((item) => ({ item, away: apart(o, item.r, mark) })).filter(({ away }) => away <= (free ? 1 : 0.5)).sort((a, b) => a.away - b.away);
    const same = close.filter(({ away }) => away - close[0].away < 0.25).map(({ item }) => item);
    if (same.length === 1) {
      const [item] = same;
      join(item, text, mark, unit);
      if (item.main.kind !== "note" && text.length <= 60) {
        (item.r.beside ??= []).push(text);
        others.set(o, "joined");
        continue;
      }
    } else for (const item of same) {
      heed(item, `${text} stands beside it, and as near to another size: the page does not know to which one it belongs.`, 0.8);
      if (item.main.kind !== "note") item.main.words = together(item.main.words, `${text}?`);
    }
    if (mark?.tolerance && free) others.set(o, "tolerance");
  }
  // A tolerance frame hangs below its size, or stands behind it.
  for (const { r, text } of frames([...others.keys()], others, near)) {
    let best = { away: 1, item: null };
    for (const item of items) {
      if (dot(r.along, item.r.along) < 0.999) continue;
      const [along, across] = space(r.frame, item.r);
      const away = along / (1.5 * item.r.size) + across / (1.6 * item.r.size);
      if (away < best.away) best = { away, item };
    }
    if (!best.item) continue;
    const { main } = best.item;
    const words = text.replace(" (tolerance, not read)", "");
    heed(best.item, `A tolerance frame stands at it, and is not read: ${words}.`, 0.95);
    if (main.kind !== "note") main.words = together(main.words, words);
  }
}

// General tolerances: texts with a ± that stand at no size and have no number of their own before it. They hold for many sizes, and are written into none.
export const general = (others) => [...others].filter(([r, why]) => !["frame", "joined", "tolerance", "second"].includes(why) && /±|\+ ?\/ ?-/.test(r.text) && !/\d ?["”°]? ?(?:±|\+ ?\/ ?-)/.test(r.text)).map(([r]) => r.text);
