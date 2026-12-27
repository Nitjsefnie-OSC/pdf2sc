// Reads a clean picture of a flat part with one outline of straight edges (#31): the outline, the dimension lines, the
// numbers, and which edge or corners each one measures. It decides nothing: what is sure, worked out or asked is said in
// flat-state.js. Everything is in pixels of the picture. Original code.

import { distance } from "./geometry.js";
import { outlineOf } from "./flat-edges.js";
import { marksOf } from "./flat-marks.js";
import { joinNumbers, numbersOf, readingsOf } from "./flat-read.js";
import { pixelsOf, shapeOf, tieOf } from "./flat-solve.js";
import { cropOf } from "./scan-crop.js";
import { linesOf } from "./scan-lines.js";
import { evened, inkBelow, inkOf, pieces } from "./scan-picture.js";
import { chainsOf, thinned } from "./scan-thin.js";
import { letterHeight } from "./scan-words.js";

export const FLAT_READER = "pdf2sc outline reader 1";
const MOST = { pieces: 6000, lines: 1500, corners: 60, marks: 80 };
const SAME = [1, 0, 0, 1, 0, 0];

const no = (why) => ({ state: "none", why });

// {state: "outline", corners, half, cap, perUnit, fit, of, sizes, loose}, or {state: "none", why}.
// A size: {kind, mark, tie, readings, at, crop}; `loose`: texts that stand at no dimension line, and
// arrows that belong to none: {texts, number, arrow, box, at, crop}.
export function readFlat(grey, recognize) {
  const pic = evened(grey);
  const below = inkBelow(pic);
  const ink = inkOf(pic, below);
  const { list } = pieces(ink);
  if (list.length > MOST.pieces) return no("too much");
  const cap = letterHeight(list);
  if (!cap) return no("no letters");
  const found = linesOf(chainsOf(thinned(ink, () => true)), ink, cap);
  if (found.lines.length > MOST.lines) return no("too much");
  const outline = outlineOf(pic, found, cap);
  if (outline.state !== "outline") return no(outline.why);
  if (outline.corners.length > MOST.corners) return no("too much");
  const shape = shapeOf(outline.corners);
  if (!shape) return no("askew");

  const { marks, free, letters } = marksOf(pic, outline, below, cap);
  if (marks.length > MOST.marks) return no("too much");
  for (const mark of marks) {
    mark.tie = tieOf(shape, mark, Math.max(3, 0.12 * cap));
    // Corners are found more exactly than the tips of arrows.
    mark.long = mark.tie ? pixelsOf(shape, mark.tie) : distance(mark.a, mark.b);
  }
  const texts = numbersOf(letters, below, cap, recognize);
  const { scale, joined, loose } = joinNumbers(marks, texts, cap);
  if (!scale) return no("no scale");

  const piece = (box, up) => cropOf(grey, SAME, box, cap, up ? "up" : "level");
  const sizes = marks.map((mark) => {
    const text = joined.get(mark);
    const middle = mark.kind === "angle" ? [mark.corner[0] + mark.radius * Math.cos(mark.from + mark.sweep / 2), mark.corner[1] + mark.radius * Math.sin(mark.from + mark.sweep / 2)] : [0, 1].map((i) => (mark.a[i] + mark.b[i]) / 2);
    const box = text?.box ?? [middle[0] - 2 * cap, middle[1] - 1.2 * cap, middle[0] + 2 * cap, middle[1] + 1.2 * cap];
    const { kind, a, b, corner, sides, from, sweep, radius, long } = mark;
    return {
      kind, tie: mark.tie, mark: { kind, a, b, corner, sides, from, sweep, radius, long },
      readings: text ? readingsOf(text, mark, scale.perUnit) : [], said: text?.texts.find(Boolean) ?? null,
      box, at: [(box[0] + box[2]) / 2, (box[1] + box[3]) / 2], crop: piece(box, text?.up),
    };
  });
  // Pieces of a line can be left over; what a person would call a text has a letter in it that can be read.
  const rest = loose.filter((t) => t.texts.some((s) => /[\dA-Za-z]/.test(s)) && (t.size > 1 || t.readings.size));
  const beside = (a) => texts.some(({ box: [x0, y0, x1, y1] }) => a.tip[0] > x0 - cap / 2 && a.tip[0] < x1 + cap / 2 && a.tip[1] > y0 - cap / 2 && a.tip[1] < y1 + cap / 2);
  const lost = free.filter((a) => a.stop && !beside(a)).map(({ tip: [x, y] }) => ({ texts: [], number: null, arrow: true, box: [x - 2 * cap, y - 1.5 * cap, x + 2 * cap, y + 1.5 * cap] }));
  const left = rest.map((t) => ({ texts: [...new Set(t.texts)].slice(0, 3), number: [...t.readings.keys()][0] ?? null, arrow: false, box: t.box, up: t.up }));
  // An arrow beside a text that is left over is one thing with it.
  const near = ({ box: [x0, y0, x1, y1] }) => left.some(({ box: b }) => x1 > b[0] && x0 < b[2] && y1 > b[1] && y0 < b[3]);
  return {
    state: "outline", corners: outline.corners, half: outline.half, cap, ...scale, sizes,
    loose: [...left, ...lost.filter((a, i) => !near(a) && !lost.slice(0, i).some((o) => distance(o.box, a.box) < 4 * cap))].map(({ up, ...t }) => ({ ...t, at: [(t.box[0] + t.box[2]) / 2, (t.box[1] + t.box[3]) / 2], crop: piece(t.box, up) })),
  };
}
