// What stands beside a number in the form of step 2 (#7): its words (THRU, H7), and for a note about a depth the hole
// that is so deep. Original code.

import { showCount, showTolerance, showValue, unitSign } from "./values.js";
import { $, app } from "./work.js";

export const FIELDS = ["words", "belongs"];

// The name that the person gave and the words of the drawing, as one text; "" when there is neither.
export const beside = (d) => [d.name, d.words].filter(Boolean).join(", ");

// A size with all that the list knows about it: 4 x Ø9 +0.1 0 (THRU).
export const inFull = (d) => [showCount(d), showValue(d).replace(unitSign(d.unit), ""), showTolerance(d.tolerance), beside(d) ? `(${beside(d)})` : ""].filter(Boolean).join(" ");

const isRound = ({ kind }) => ["diameter", "radius"].includes(kind);

export function showBeside(kind, old) {
  $("words-field").hidden = kind === "note";
  $("words").value = old?.words ?? "";
  const holes = app.work.dimensions.map((d, i) => [d, i]).filter(([d]) => isRound(d));
  $("belongs").replaceChildren(new Option("Not said", ""), ...holes.map(([d, i]) => new Option(`${i + 1}: ${showValue(d)}`, d.id, false, d.id === old?.belongs_to)));
  showDepth(kind);
}

// Only a depth belongs to a hole.
export const showDepth = (kind) => { $("belongs-field").hidden = kind !== "note" || $("about").value !== "depth"; };

export const readBeside = (kind) => ({
  words: kind === "note" ? null : $("words").value.trim() || null,
  belongs_to: kind === "note" && $("about").value === "depth" ? $("belongs").value || null : null,
});

// A depth whose hole is deleted, or is no circle any more, belongs to nothing.
export function tidyDepths(dimensions) {
  for (const d of dimensions) if (d.belongs_to && !dimensions.some((x) => x.id === d.belongs_to && isRound(x))) d.belongs_to = null;
}
