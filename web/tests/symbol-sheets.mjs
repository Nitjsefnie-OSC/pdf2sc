// Tolerance frames for the tests (#111): the 14 symbols of ASME Y14.5 and ISO 1101 as strokes, in several proportions, signs
// that are none of them, and digits drawn as strokes. All made up here and drawn by us; not the forms of the reader
// (symbols.js), so that it is not tested on itself. Original code, no packages.

const round = (x, y, r, from = 0, to = 360, n = 24) => Array.from({ length: n + 1 }, (_, i) => ((from + ((to - from) * i) / n) * Math.PI) / 180).map((a) => [x + r * Math.cos(a), y + r * Math.sin(a)]);
const turned = (degrees, points) => {
  const [c, s] = [Math.cos((degrees * Math.PI) / 180), Math.sin((degrees * Math.PI) / 180)];
  return points.map(([x, y]) => [x * c - y * s, x * s + y * c]);
};
const arrow = (x, lean, long) => [turned(lean, [[0, 0], [long, 0]]), turned(lean, [[long - 0.33, 0.12], [long, 0], [long - 0.33, -0.12]])].map((s) => s.map(([u, v]) => [u + x, v - 0.35]));

// Each symbol in some forms: lists of points around (0, 0), y up, about 1 high.
export const SHAPES = {
  "⏤": [[[[-0.5, 0], [0.5, 0]]], [[[-0.45, 0.02], [0.48, 0.02]]]],
  "⏥": [[[[-0.6, -0.25], [0.35, -0.25], [0.6, 0.25], [-0.35, 0.25], [-0.6, -0.25]]], [[[-0.62, -0.3], [0.28, -0.3], [0.62, 0.3], [-0.28, 0.3], [-0.62, -0.3]]]],
  "○": [[round(0, 0, 0.45)], [round(0, 0, 0.35, 0, 360, 40)]],
  "⌭": [[round(0, 0, 0.3), turned(60, [[-0.5, 0.3], [0.5, 0.3]]), turned(60, [[-0.5, -0.3], [0.5, -0.3]])], [round(0, 0, 0.28), turned(62, [[-0.52, 0.28], [0.4, 0.28]]), turned(62, [[-0.4, -0.28], [0.52, -0.28]])]],
  "⌒": [[round(0, -0.25, 0.5, 0, 180)], [round(0, -0.3, 0.55, 15, 165)]],
  "⌓": [[round(0, -0.25, 0.5, 0, 180), [[-0.5, -0.25], [0.5, -0.25]]], [round(0, -0.2, 0.45, 0, 180, 40), [[-0.45, -0.2], [0, -0.2]], [[0, -0.2], [0.45, -0.2]]]],
  "∠": [[[[0.5, -0.3], [-0.5, -0.3], [0.4, 0.3]]], [[[-0.5, -0.25], [0.5, -0.25]], [[-0.5, -0.25], [0.42, 0.18]]]],
  "⟂": [[[[-0.5, -0.4], [0.5, -0.4]], [[0, -0.4], [0, 0.45]]], [[[-0.45, -0.35], [0.45, -0.35]], [[0, -0.35], [0, 0.28]]]],
  "∥": [[[[-0.4, -0.45], [0.1, 0.45]], [[-0.1, -0.45], [0.4, 0.45]]], [[[-0.42, -0.45], [0, 0.45]], [[0, -0.45], [0.42, 0.45]]]],
  "⌖": [[round(0, 0, 0.3), [[-0.5, 0], [0.5, 0]], [[0, -0.5], [0, 0.5]]], [round(0, 0, 0.34, 0, 360, 40), [[-0.52, 0], [0.52, 0]], [[0, -0.52], [0, 0.52]]]],
  "◎": [[round(0, 0, 0.45), round(0, 0, 0.24)], [round(0, 0, 0.45), round(0, 0, 0.29)]],
  "⌯": [[[[-0.5, 0], [0.5, 0]], [[-0.3, 0.25], [0.3, 0.25]], [[-0.3, -0.25], [0.3, -0.25]]]],
  "↗": [arrow(-0.3, 48, 1)],
  "⌰": [[...arrow(-0.55, 50, 1), ...arrow(0.05, 50, 1), [[-0.55, -0.35], [0.05, -0.35]]]],
};

// What can stand in the first cell and is no symbol of a tolerance.
export const STRANGE = {
  "a counterbore": [[[-0.45, 0.2], [-0.45, -0.25], [0.45, -0.25], [0.45, 0.2]]],
  "a countersink": [[[-0.45, 0.35], [0, -0.35], [0.45, 0.35]]],
  "a diameter": [round(0, 0, 0.32), [[-0.3, -0.5], [0.3, 0.5]]],
  "a box": [[[-0.35, -0.35], [0.35, -0.35], [0.35, 0.35], [-0.35, 0.35], [-0.35, -0.35]]],
  "a cross": [[[-0.4, -0.4], [0.4, 0.4]], [[-0.4, 0.4], [0.4, -0.4]]],
  "a triangle": [[[-0.45, -0.35], [0.45, -0.35], [0, 0.4], [-0.45, -0.35]]],
  "two level lines": [[[-0.45, 0.14], [0.45, 0.14]], [[-0.45, -0.14], [0.45, -0.14]]],
  "a bow and a slash": [round(0, -0.25, 0.5, 0, 180), [[-0.3, -0.4], [0.3, 0.4]]],
};

// Strokes in PDF, from the lower left corner. `at`: the middle; `size`: how long 1 is.
export const strokes = (shape, [x, y], size) => shape.map((s) => `${s.map(([u, v], i) => `${(x + u * size).toFixed(2)} ${(y + v * size).toFixed(2)} ${i ? "l" : "m"}`).join(" ")} S`).join("\n");

// A tolerance frame in PDF: `shape` in the first cell (null: a cell without anything), then the texts of the others. A text is
// "0.05", or ["0.05", "M"] with the letter in a circle. `x`, `y`: its lower left corner.
export function framePdf(shape, texts, [x, y], { high = 22, size = 13, first = 26 } = {}) {
  const wide = texts.map((t) => (Array.isArray(t) ? 7 * t[0].length + 32 : 7 * t.length + 14));
  const posts = [x, x + first];
  for (const w of wide) posts.push(posts.at(-1) + w);
  const out = [`${x} ${y} m ${posts.at(-1)} ${y} l S`, `${x} ${y + high} m ${posts.at(-1)} ${y + high} l S`, ...posts.map((p) => `${p} ${y} m ${p} ${y + high} l S`)];
  if (shape) out.push(strokes(shape, [x + first / 2, y + high / 2], size));
  const text = (t, u, s = 12) => out.push(`BT /F1 ${s} Tf ${u.toFixed(2)} ${(y + high / 2 - 0.36 * s).toFixed(2)} Td (${t}) Tj ET`);
  texts.forEach((t, i) => {
    text(Array.isArray(t) ? t[0] : t, posts[i + 1] + 6);
    if (!Array.isArray(t)) return;
    const middle = posts[i + 2] - 14;
    text(t[1], middle - (t[1] === "M" ? 4.2 : 3.2), 10);
    out.push(strokes([round(0, 0, 1, 0, 360, 36)], [middle, y + high / 2], 7.5));
  });
  return out.join("\n");
}

// Digits as strokes, 1 high, from their lower left corner, as a plotter draws them.
const DIGITS = {
  1: [[[0.12, 0.8], [0.35, 1], [0.35, 0]]],
  2: [[...round(0.3, 0.7, 0.3, 165, -35, 10), [0, 0], [0.62, 0]]],
  4: [[[0.48, 0], [0.48, 1], [0, 0.3], [0.65, 0.3]]],
  5: [[[0.56, 1], [0.08, 1], [0.04, 0.55], ...round(0.27, 0.33, 0.32, 125, -145, 12)]],
  7: [[[0, 1], [0.6, 1], [0.2, 0]]],
  0: [[...round(0.31, 0.69, 0.31, 0, 180, 10), ...round(0.31, 0.31, 0.31, 180, 360, 10), [0.62, 0.69]]],
};
export const digits = (text, [x, y], size) => [...String(text)].map((c, i) => strokes(DIGITS[c], [x + 0.9 * i * size, y], size)).join("\n");
