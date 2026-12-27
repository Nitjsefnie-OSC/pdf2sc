// What the person said about a flat outline that is no row of the list (#31): a size that was taken away, what stands in line,
// that holes go through, and what was looked at. Each can be taken back, and is then asked again. Original code.

import { notInOneLine, takeIn } from "./flat-state.js";

function lineText({ shape }, pairs) {
  const isHole = ({ axis }, level) => shape.levels[axis].slice(shape.n).includes(level);
  const kinds = new Set(pairs.flatMap((p) => [isHole(p, p.a), isHole(p, p.b)]));
  const what = kinds.size === 2 ? "A hole and an edge" : kinds.has(true) ? "Holes" : "Two edges";
  return `${what} that look in line: ${pairs[0].same ? "they are" : "they are not"}`;
}

// [{text, undo(state)}]: `undo` gives the state without this answer.
export function saidOf(state) {
  const { out, sames, through, linesSeen, looseSeen, odd } = state;
  const lines = [...new Set(sames.map((s) => s.by))];
  return [
    ...out.map(({ size, as }) => ({ text: `${size.said ? `"${size.said}"` : "A dimension line without a number"} ${as === "thickness" ? "is the thickness" : "is no size of this part"}`, undo: (s) => takeIn(s, size.id) })),
    ...lines.map((by) => ({ text: lineText(state, sames.filter((s) => s.by === by)), undo: (s) => notInOneLine(s, by) })),
    through && { text: "The holes go through", undo: (s) => ({ ...s, through: false }) },
    linesSeen && { text: "The part is flat where something is drawn inside", undo: (s) => ({ ...s, linesSeen: false }) },
    looseSeen && { text: "The texts that are in no size do not change the part", undo: (s) => ({ ...s, looseSeen: false }) },
    odd && { text: "All sizes are right, though the picture looks different", undo: (s) => ({ ...s, odd: false }) },
  ].filter(Boolean);
}
