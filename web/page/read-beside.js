// What stands beside a size as a text of its own (#6). The rule: EVERY text near a size that the page did not take
// in full makes that size doubtful, and is shown beside it, whatever its words are. Only what is then done with
// the text depends on its words. The distances were chosen on our own drawings. Original code.

import { frames } from "./read-sheet.js";
import { corners, middle } from "./read-texts.js";
import { markOf, readable, together } from "./read-words.js";
import { parseTolerance } from "./values.js";

const dot = (a, b) => a[0] * b[0] + a[1] * b[1];
const SHOWN = 120; // letters of a text in a hint; the whole text stands in the list
const NAME = 60; // letters that go into the name of a size, which holds 80 (docs/format.md)

// The free space between two boxes in the direction of the letters: [along, across].
const space = (a, b) => [Math.max(0, a.x0 - b.x1, b.x0 - a.x1), Math.max(0, a.low - b.high, b.low - a.high)];

const round = (r) => ({ r, at: middle(r), reach: Math.hypot(r.x1 - r.x0, r.high - r.low) / 2 });

// How far a text stands from a size, whatever its direction; 1 is the edge of "near": 3 letters beside it, or `high` above
// or below it.
function apart(o, s, high = 1.5) {
  const em = Math.max(o.r.size, s.r.size);
  if (Math.hypot(o.at[0] - s.at[0], o.at[1] - s.at[1]) > o.reach + s.reach + 3 * em) return Infinity;
  const on = corners(o.r).map(s.r.local);
  const [xs, ys] = [on.map((p) => p[0]), on.map((p) => p[1])];
  const [along, across] = space({ x0: Math.min(...xs), x1: Math.max(...xs), low: Math.min(...ys), high: Math.max(...ys) }, s.r);
  return along / (3 * em) + across / (high * em);
}

export function heed({ main }, hint, by = 0.9) {
  main.sure *= by;
  main.look = true;
  main.hints.push(hint);
}

// So many texts are named at one size; then only how many more there are. Each of them stands in the list all the same.
const MOST = 6;

const TAKEN = "stands a little away from the number, and is taken as its";

function join(item, text, mark, unit) {
  const { main } = item;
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

// All that a run holds, also what stands above, below or behind it.
export const textOf = (r) => [r.text, ...(r.limits ?? []), ...(r.pair?.slice(1) ?? []), r.after].filter(Boolean).join(" ");

const shown = (text) => (text.length > SHOWN ? `${readable(text.slice(0, SHOWN))}...` : readable(text));

// `items`: the sizes, once each has its line; `stray`: those of them that belong to no line, or are a number among
// words. `others`: the texts that are no size; the reason of one that a size has taken becomes "joined", and that
// of a tolerance without a size "tolerance".
export function beside(items, stray, others, near, unit, comments = []) {
  const more = new Map(); // item -> how many texts are near it
  const named = (item, hint, by) => {
    more.set(item, (more.get(item) ?? 0) + 1);
    if (more.get(item) <= MOST) heed(item, hint, by);
  };
  const sizes = items.map((item) => ({ item, ...round(item.r) }));
  const texts = [...others].filter(([, why]) => !["second", "frame"].includes(why)).map(([r, why]) => ({ why, ...round(r) }));
  for (const o of [...texts, ...stray.map((item) => ({ own: item, ...round(item.r) }))]) {
    const text = textOf(o.r);
    const mark = o.own ? null : markOf(text);
    const free = o.why === "note";
    const close = sizes.filter((s) => s.item !== o.own).map((s) => ({ ...s, away: apart(o, s) })).filter(({ away }) => away <= 1).sort((a, b) => a.away - b.away);
    const [first, next] = close;
    const clear = first && (!next || next.away - first.away >= 0.25);
    // A text at the edge, in a table and so on goes to a size only when its meaning is known and it is very near.
    const may = free || (mark && first?.away <= 0.5);
    let taker = null;
    if (may && clear && first.item.main.kind !== "note" && dot(o.r.along, first.r.along) > 0.999 && together(first.item.main.words, text).length <= NAME) {
      taker = first.item;
      join(taker, text, mark, unit);
      others.set(o.r, "joined");
    }
    for (const { item } of close) {
      if (item === taker) continue;
      if (o.own) named(item, `${shown(text)} stands near it, and is in the list by itself, but not certain. Does it belong to this one?`);
      else if (taker) named(item, `${shown(text)} stands near it too. The page has put it to a size that is nearer.`);
      else if (may && !clear) {
        named(item, `${shown(text)} stands beside it, and as near to another size: the page does not know to which one it belongs.`, 0.8);
        if (item.main.kind !== "note" && text.length <= NAME) item.main.words = together(item.main.words, `${text}?`);
      } else named(item, `Near it stands ${shown(text)}. The page does not know whether that belongs to it.`);
    }
    if (mark?.tolerance && free && !taker) others.set(o.r, "tolerance");
  }
  // A tolerance frame hangs below its size, or stands behind it, up to as far away as any other text, in any direction.
  for (const { r, text } of frames([...others.keys()], others, near)) {
    const box = { ...r, ...r.frame };
    const frame = round(box);
    const close = sizes.map(({ item, ...s }) => ({ item, away: apart(frame, s, 1.6) })).filter(({ away }) => away <= 1).sort((a, b) => a.away - b.away);
    for (const [i, { item }] of close.entries()) {
      const words = text.replace(" (tolerance, not read)", "");
      named(item, `A tolerance frame stands at it, and is not read: ${words}.`, 0.95);
      if (!i && item.main.kind !== "note") item.main.words = together(item.main.words, words);
    }
  }
  // A comment, a stamp or a form field that lies on a size or near it: it can be a correction of this very size.
  for (const { text, box } of comments) for (const { item, r } of sizes) {
    const on = box.map(r.local);
    const [xs, ys] = [on.map((p) => p[0]), on.map((p) => p[1])];
    const [along, across] = space({ x0: Math.min(...xs), x1: Math.max(...xs), low: Math.min(...ys), high: Math.max(...ys) }, r);
    if (along / (3 * r.size) + across / (1.5 * r.size) <= 1) named(item, `A comment, a stamp or a form field of the file lies ${along || across ? "near" : "on"} it: ${shown(text)}. It can change this size.`);
  }
  for (const [item, n] of more) if (n > MOST) heed(item, `And ${n - MOST} more texts stand near it. They are in the list of the texts that are no sizes, or are sizes of their own.`, 1);
}

// General tolerances: texts with a ± that stand at no size and have no number of their own before it. They hold for many sizes, and are written into none.
export const general = (others) => [...others].filter(([r, why]) => !["frame", "joined", "tolerance", "second"].includes(why) && /±|\+ ?\/ ?-/.test(r.text) && !/\d ?["”°]? ?(?:±|\+ ?\/ ?-)/.test(r.text)).map(([r]) => r.text);
