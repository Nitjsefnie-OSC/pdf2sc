// The 14 symbols of a tolerance frame (#111): their names as in ASME Y14.5 and ISO 1101, and which of them a drawn sign is. The
// strokes of the sign are laid over strokes that we draw here for each symbol, in the forms that programs give it. Both have
// to cover each other, nothing may be left over, and no second symbol may be nearly as like: else it is "?" and never a guess.
// The comparison is textbook (the distance of two sets of points, both ways). Original code.

export const SYMBOLS = {
  "⏤": "straightness", "⏥": "flatness", "○": "circularity", "⌭": "cylindricity", "⌒": "profile of a line", "⌓": "profile of a surface", "∠": "angularity",
  "⟂": "perpendicularity", "∥": "parallelism", "⌖": "position", "◎": "concentricity", "⌯": "symmetry", "↗": "circular runout", "⌰": "total runout",
};
// Other letters of a font that are drawn in the same way.
const SAME = { "⊥": "⟂", "◯": "○", "⌾": "◎", "//": "∥", "⫽": "∥", "▱": "⏥" };
export const symbolOf = (text) => (Object.hasOwn(SYMBOLS, text) ? text : Object.hasOwn(SAME, text) ? SAME[text] : null);

// The letters that stand in a circle behind a tolerance or a datum: at maximum material Ⓜ, at least material Ⓛ, free state Ⓕ ...
const CIRCLED = { E: "Ⓔ", F: "Ⓕ", L: "Ⓛ", M: "Ⓜ", P: "Ⓟ", S: "Ⓢ", T: "Ⓣ", U: "Ⓤ" };
export const circled = (letter) => (Object.hasOwn(CIRCLED, letter) ? CIRCLED[letter] : null);

const STEP = 0.025; // between two points, of the size of the sign
const NEAR = 0.06; // so far apart may the two be at most places
const FAR = 0.13; // and at every place
const CLEAR = 1.4; // so many times as far away has the next symbol to be

// Strokes, y up. All parts of a symbol in any size: they are made to fit later.
const round = (x, y, r, from = 0, to = 360) => Array.from({ length: 41 }, (_, i) => ((from + ((to - from) * i) / 40) * Math.PI) / 180).map((a) => [x + r * Math.cos(a), y + r * Math.sin(a)]);
const line = (...points) => points;
const level = (x0, x1, y) => line([x0, y], [x1, y]);

// A runout arrow from (x, 0), `lean` degrees over the level; its head is drawn open, closed, or filled.
function arrow(x, lean, long, head, form) {
  const a = (lean * Math.PI) / 180;
  const tip = [x + long * Math.cos(a), long * Math.sin(a)];
  const legs = [-1, 1].map((s) => a + s * 0.35).map((b) => [tip[0] - head * Math.cos(b), tip[1] - head * Math.sin(b)]);
  const back = [(legs[0][0] + legs[1][0]) / 2, (legs[0][1] + legs[1][1]) / 2];
  if (form === "open") return [line([x, 0], tip), line(legs[0], tip, legs[1])];
  return [line([x, 0], form === "filled" ? tip : back), line(legs[0], tip, legs[1], legs[0])];
}
const across = (...lists) => lists.reduce((all, list) => all.flatMap((a) => list.map((b) => [...a, b])), [[]]);
const HEADS = ["open", "closed", "filled"];

const FORMS = {
  "⏤": [[level(0, 1, 0)]],
  "⏥": across([0.3, 0.45, 0.6], [0.45, 0.6, 0.75], [1, 1.35]).map(([lean, high, wide]) => [line([0, 0], [wide, 0], [wide + lean * high, high], [lean * high, high], [0, 0])]),
  "○": [[round(0, 0, 1)]],
  "⌭": across([50, 60, 70], [1, 1.35, 1.65], [0, 0.35]).map(([lean, long, shift]) => {
    const a = (lean * Math.PI) / 180;
    const side = (s) => [-long + s * shift, long + s * shift].map((t) => [s * Math.sin(a) + t * Math.cos(a), -s * Math.cos(a) + t * Math.sin(a)]);
    return [round(0, 0, 1), side(-1), side(1)];
  }),
  "⌒": [0, 12, 25].map((cut) => [round(0, 0, 1, cut, 180 - cut)]),
  // Half a round, or a little less on two short sides.
  "⌓": [[round(0, 0, 1, 0, 180), level(-1, 1, 0)], ...[10, 22].map((cut) => {
    const [x, y] = [Math.cos((cut * Math.PI) / 180), Math.sin((cut * Math.PI) / 180)];
    return [round(0, 0, 1, cut, 180 - cut), line([-x, y], [-x, 0], [x, 0], [x, y])];
  }), [round(0, 0, 1, 20, 160), level(-0.94, 0.94, 0.342)]],
  "∠": across([25, 30, 37, 45], [0.85, 1, 1.15]).map(([lean, long]) => [line([1, 0], [0, 0], [long * Math.cos((lean * Math.PI) / 180), long * Math.sin((lean * Math.PI) / 180)])]),
  "⟂": [0.6, 0.75, 0.9, 1.05].map((high) => [level(-0.5, 0.5, 0), line([0, 0], [0, high])]),
  "∥": across([55, 60, 68], [0.25, 0.35, 0.45, 0.55]).map(([lean, apart]) => [0, apart].map((x) => line([x, 0], [x + Math.cos((lean * Math.PI) / 180), Math.sin((lean * Math.PI) / 180)]))),
  "⌖": [1.25, 1.5, 1.75, 2].map((long) => [round(0, 0, 1), level(-long, long, 0), line([0, -long], [0, long])]),
  "◎": [0.45, 0.55, 0.65, 0.75].map((r) => [round(0, 0, 1), round(0, 0, r)]),
  "⌯": across([0.45, 0.6, 0.7], [0.2, 0.28, 0.36]).map(([short, apart]) => [level(-0.5, 0.5, 0), level(-short / 2, short / 2, apart), level(-short / 2, short / 2, -apart)]),
  "↗": across([40, 45, 52, 60], [0.25, 0.35, 0.48], HEADS).map(([lean, head, form]) => arrow(0, lean, 1, head, form)),
  "⌰": across([45, 52, 60], [0.45, 0.6, 0.8], [0.25, 0.38], HEADS).map(([lean, apart, head, form]) => [...arrow(0, lean, 1, head, form), ...arrow(apart, lean, 1, head, form), level(0, apart, 0)]),
};

// Points along the strokes, moved and made smaller so that the longer side of all of it is 1: {points, wide, high}.
function laid(strokes) {
  const all = strokes.flat();
  if (!all.length) return null;
  const [x0, x1, y0, y1] = [0, 1].flatMap((i) => all.reduce(([a, b], p) => [Math.min(a, p[i]), Math.max(b, p[i])], [Infinity, -Infinity]));
  const size = Math.max(x1 - x0, y1 - y0);
  if (!(size > 0)) return null;
  const at = ([x, y]) => [(x - (x0 + x1) / 2) / size, (y - (y0 + y1) / 2) / size];
  const seen = new Map();
  const put = (p) => seen.set(Math.round(p[0] / STEP) * 1000 + Math.round(p[1] / STEP), p);
  for (const s of strokes) {
    if (s.length === 1) put(at(s[0]));
    for (let i = 1; i < s.length; i += 1) {
      const [a, b] = [at(s[i - 1]), at(s[i])];
      const n = Math.max(1, Math.ceil(Math.hypot(b[0] - a[0], b[1] - a[1]) / STEP));
      for (let k = 0; k <= n; k += 1) put([a[0] + ((b[0] - a[0]) * k) / n, a[1] + ((b[1] - a[1]) * k) / n]);
    }
  }
  return { points: [...seen.values()], wide: (x1 - x0) / size, high: (y1 - y0) / size };
}

// Signs that look like one of them and are none: a stroke, a diameter, a box, a counterbore, a countersink, a depth, equal lines.
const turned = (lean, from, to) => line(...[from, to].map((t) => [t * Math.cos((lean * Math.PI) / 180), t * Math.sin((lean * Math.PI) / 180)]));
const OTHERS = [
  ...[30, 45, 60, 75].map((lean) => [turned(lean, 0, 1)]),
  ...across([45, 55, 65], [1, 1.3, 1.6]).map(([lean, long]) => [round(0, 0, 1), turned(lean, -long, long)]),
  ...[0.4, 0.6, 1].flatMap((high) => [[line([0, 0], [1, 0], [1, high], [0, high], [0, 0])], [line([0, high], [0, 0], [1, 0], [1, high])]]),
  [line([-0.6, 1], [0, 0], [0.6, 1])], [level(-0.5, 0.5, 1), line([0, 1], [0, 0]), line([-0.3, 0.5], [0, 0], [0.3, 0.5])],
  ...[0.25, 0.4].flatMap((apart) => [[level(0, 1, 0), level(0, 1, apart)], [level(0, 1, 0), level(0, 1, apart), level(0, 1, -apart)]]),
];

let known = null;
const templates = () => (known ??= [...Object.entries(FORMS), ["?", OTHERS]].flatMap(([sign, forms]) => forms.map((f) => ({ sign, ...laid(f) }))));

// How far the points of `a` are from those of `b`: at nearly all of them, and at the worst; Infinity when that is too far.
function away(a, b) {
  const all = a.map(([x, y]) => Math.sqrt(b.reduce((d, [u, v]) => Math.min(d, (x - u) ** 2 + (y - v) ** 2), Infinity))).sort((p, q) => p - q);
  return all.at(-1) > FAR ? Infinity : all[Math.floor(0.92 * (all.length - 1))];
}

// Which symbol these strokes are, or "?". `strokes`: lists of points, y up. "": there are none.
export function symbolLike(strokes) {
  const mine = laid(strokes);
  if (!mine) return "";
  const by = new Map();
  for (const { sign, points, wide, high } of templates()) {
    if (Math.abs(wide - mine.wide) > 2 * NEAR || Math.abs(high - mine.high) > 2 * NEAR) continue;
    const d = Math.max(away(mine.points, points), away(points, mine.points));
    if (d < (by.get(sign) ?? Infinity)) by.set(sign, d);
  }
  const [best, next] = [...by].sort((a, b) => a[1] - b[1]);
  return best && best[1] < NEAR && !(next && next[1] < CLEAR * best[1] + 0.01) ? best[0] : "?";
}
