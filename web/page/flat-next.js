// The one thing to ask next about a flat outline (#31), or nothing. What is not sure comes first, then what does not add up,
// then each size that was read, for a picture can be misread (docs/decisions/5-scans.md), then what is missing, and at the end
// what the outline does not prove: whether holes go through, and what else is drawn or written there. Original code.

import { equalTo } from "./flat-holes.js";
import { inLine, leadsOn, round, slackOf } from "./flat-state.js";
import { textOf } from "./flat-sum.js";

// What the plugin knows beside a hole (plugin/src/build/given.rs), and a fit.
const THRU = /\bTHR(?:U|OUGH)\b\.?(?: ALL\b\.?)?(?: HOLES?\b)?/gi;
const KNOWN = /\b(?:TYP(?:ICAL)?|REF|BSC|BASIC)\b\.?|for reference|(?<![\w.])(?:[A-Z]{1,2}|[a-z]{1,2})\d{1,2}(?![\w.])/g;

export const isThrough = ({ words }) => (words ?? "").search(THRU) >= 0;
export const otherWords = ({ words }) => (words ?? "").replace(THRU, " ").replace(KNOWN, " ").replace(/[\s,;().]+/g, " ").trim();

// How far a value is from its line in the picture: in pixels, an angle as at the end of a line of 100.
const misfit = (state, { kind, value, measured }) => Math.abs(value - measured) * (kind === "angle" ? 1.75 : state.perUnit);

// `now`: settle(state). Gives {type, row, ...} for flat-ask.js.
export function nextOf(state, now) {
  const { list, clashes, all, cover, done, wrong } = now;
  const { shape } = state;
  const lost = list.find((r) => r.ask === "place");
  if (lost) return { type: "place", row: lost };
  const open = list.find((r) => r.how === "unsure");
  if (open) return { type: open.ask, row: open };
  // Sizes that do not add up: of all that are in it, the one that the person has not said yet and that fits its line worst.
  const inIt = list.filter((r) => r.size && !r.size.seen && r.value !== null && clashes.some(({ row, sum }) => row === r || sum.uses.has(r.id)));
  const [part] = inIt.sort((a, b) => misfit(state, b) - misfit(state, a));
  if (part) {
    const mine = clashes.find(({ row }) => row === part);
    const { row, sum } = mine ?? clashes.find((c) => c.sum.uses.has(part.id));
    return { type: "sum", row: part, value: mine ? round(sum.value, 0.005) : null, reason: mine ? textOf(sum) : `${row.text} is not ${textOf(sum)}`, uses: [row.id, ...sum.uses].filter((id) => id !== part.id) };
  }
  if (clashes.length) return { type: "never", rows: clashes.map(({ row }) => row) };
  const each = list.find((r) => r.how === "read");
  if (each) return { type: "each", row: each };

  const rounds = list.filter((r) => r.size && r.tie.round !== undefined);
  const twice = rounds.find((r, i) => rounds.slice(0, i).some((o) => o.tie.round === r.tie.round));
  if (twice) return { type: "twice", row: twice };
  const strange = rounds.find((r) => otherWords(r.size));
  if (strange) return { type: "words", row: strange };
  // A count that does not fit what is drawn. A length stands for one place here.
  const many = list.find((r) => r.size && !r.size.typical && r.size.count !== (cover.of.get(r.id)?.length ?? 1));
  if (many) return { type: "count", row: many, there: cover.of.get(many.id)?.length ?? 1 };
  const bare = list.find((r) => r.tie.round !== undefined && r.value === null);
  if (bare) {
    const same = equalTo(shape.holes, bare.tie.round);
    const like = rounds.find((r) => same.includes(r.tie.round));
    return { type: "bare", row: bare, like: like ?? null, all: same.length };
  }

  const [edge] = done ? [] : inLine(state, all, false);
  if (edge) return { type: "same", pairs: [edge] };
  const pairs = done ? [] : inLine(state, all, true);
  if (pairs.length) return { type: "row", pairs };
  if (!done) {
    // A dimension line without a number that can be read, then the longest edge, then the holes.
    const left = list.filter((r) => r.value === null).sort((a, b) => Boolean(b.size) - Boolean(a.size) || /^p/.test(a.id) - /^p/.test(b.id) || b.measured - a.measured);
    const known = list.filter((r) => r.value !== null && r.how !== "worked");
    const next = left.find((r) => leadsOn(state, all, known, slackOf(known), r.tie)) ?? left[0];
    return next ? { type: "missing", row: next } : { type: "never", rows: [] };
  }
  if (wrong === "crossed" || wrong === "room") return { type: wrong };
  if (wrong && !state.odd) return { type: "unlike" };
  const deep = rounds.filter((r) => !isThrough(r.size));
  if (deep.length && !state.through) return { type: "through", rows: deep };
  if (state.lines.length && !state.linesSeen) return { type: "lines", lines: state.lines };
  // Texts that belong to no size: perhaps one that was not understood, or a bend, a thread, how thick it is.
  return state.loose.length && !state.looseSeen ? { type: "loose", loose: state.loose } : null;
}
