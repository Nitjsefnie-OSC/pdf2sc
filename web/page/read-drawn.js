// Are the letters of this page drawn as lines (#111)? Some programs write the numbers of a drawing as strokes or as filled
// shapes and only a few words of the sheet as text. Then the file says nothing of the sizes, and the page has to be read as a
// picture. What looks like a row of letters: small groups of strokes of one height, close beside each other. Original code.

import { distance } from "./geometry.js";
import { boxOf, clipped, Near } from "./read-near.js";

const [LOW, HIGH] = [3, 30]; // points: so high can a letter be
const FEW = 60; // texts of the file: with more the sheet says enough by itself
const ENOUGH = 8; // letters: a scale bar or a logo has fewer
const MOST = 40_000; // strokes that are looked at
const CROWD = 24; // groups so close to one that it is no letter: hatching, a picture made of strokes
const LOOKS = 1_000_000; // places that are compared, so that no page can make this slow

// The boxes of the strokes and small shapes whose ends or corners meet: slanted letters that stand close are not one.
function groups({ lines, arcs, fills }) {
  const small = [];
  const put = (points, box = boxOf(points), fitted = false) => {
    if (small.length < MOST && box[2] - box[0] <= HIGH && box[3] - box[1] <= HIGH) small.push({ points, box, fitted });
  };
  for (const f of fills) if (f.length > 4) put(f);
  // An arc is as large as all of it, not as its ends lie apart.
  for (const { centre: [x, y], radius: r, from, sweep, ends } of arcs) if (r <= HIGH) put(ends, boxOf(Array.from({ length: 13 }, (_, i) => from + (sweep * i) / 12).map((a) => [x + r * Math.cos(a), y + r * Math.sin(a)])), true);
  for (const [a, b] of lines) if (distance(a, b) <= HIGH) put([a, b]);
  const parent = small.map((_, i) => i);
  const root = (i) => {
    let k = i;
    while (parent[k] !== k) k = parent[k] = parent[parent[k]];
    return k;
  };
  const at = new Map();
  small.forEach(({ points, fitted }, i) => {
    for (const [x, y] of points) {
      // An arc through many places ends a little beside the last one: it meets what ends about 0.2 points from there.
      const [u, v] = fitted ? [Math.floor(5 * x), Math.floor(5 * y)] : [Math.round(5 * x), Math.round(5 * y)];
      for (const key of fitted ? [`${u} ${v}`, `${u + 1} ${v}`, `${u} ${v + 1}`, `${u + 1} ${v + 1}`] : [`${u} ${v}`]) {
        if (at.has(key)) parent[root(i)] = root(at.get(key));
        else at.set(key, i);
      }
    }
  });
  const out = new Map();
  small.forEach(({ box: b }, i) => {
    const a = out.get(root(i)) ?? b;
    out.set(root(i), [Math.min(a[0], b[0]), Math.min(a[1], b[1]), Math.max(a[2], b[2]), Math.max(a[3], b[3])]);
  });
  return [...out.values()];
}

// Do enough letters stand in rows of such groups, in any direction? What is one: beside two of them, at the same step, stands a third one.
function lettersDrawn(content) {
  let looks = 0;
  const all = groups(content).map(([x0, y0, x1, y1]) => ({ x: (x0 + x1) / 2, y: (y0 + y1) / 2, size: Math.max(x1 - x0, y1 - y0) })).filter(({ size }) => size >= LOW && size <= HIGH);
  const near = new Near();
  for (const a of all) near.add(a, [a.x, a.y, a.x, a.y]);
  const at = (x, y, by) => {
    const found = near.in([x - by, y - by, x + by, y + by]);
    looks += found.length + 1;
    return found;
  };
  const like = (a, b) => a !== b && Math.min(a.size, b.size) > 0.65 * Math.max(a.size, b.size);
  const seen = new Set();
  for (const a of all) {
    if (looks > LOOKS) return false;
    const beside = at(a.x, a.y, 1.3 * a.size);
    if (beside.length > CROWD) continue;
    for (const b of beside) {
      if (!like(a, b) || Math.hypot(a.x - b.x, a.y - b.y) < 0.35 * a.size) continue;
      const c = at(2 * b.x - a.x, 2 * b.y - a.y, 0.5 * a.size).find((o) => like(o, b) && o !== a);
      if (c) for (const o of [a, b, c]) seen.add(o);
    }
    if (seen.size >= ENOUGH) return true;
  }
  return false;
}

// Has this page, read as text, to be read as a picture too? Not when one of its sizes stands at a line: then its texts say the sizes.
const saysSizes = (sizes) => sizes.some((s) => s.kind !== "note" && s.points.length);
export const isDrawn = (content, sizes) => !saysSizes(sizes) && content.texts.length < FEW && lettersDrawn(content);

// Does a line of the drawing run close to this size? Its arrows can have a form that the page does not know, but something meets it at
// an end: an arrow, or the line that it measures from. At the rule over the number of a page nothing does.
function besideLine({ box }, near) {
  const grown = ([x0, y0, x1, y1], by) => [x0 - by, y0 - by, x1 + by, y1 + by];
  const around = grown(boxOf(box), distance(box[0], box[3]));
  const across = ([a, b], [p, q]) => Math.abs((b[0] - a[0]) * (q[1] - p[1]) - (b[1] - a[1]) * (q[0] - p[0])) > 0.1 * distance(a, b) * distance(p, q);
  return near.in(around).some(({ line }) => line && clipped(line, around) && [line[0], line[1]].some((end) => {
    const at = grown([...end, ...end], 0.5);
    return near.fills.in(at).length > 0 || near.in(at).some((o) => o.line && across(line, o.line) && clipped(o.line, at));
  }));
}

// The same for a drawing that is a picture among real words, as in a book (#50, #134). A number that stands at no line, such as the
// one of the page, is no size of it. `lines`: how many dimension lines and leaders the page itself has; `near`: its shapes.
const PICTURE = 0.1; // of the page: a logo is smaller
export const isPicture = (content, sizes, lines, near) => content.pictures > PICTURE && (!sizes.length || (!lines && !saysSizes(sizes) && !sizes.some((s) => s.kind !== "note" && besideLine(s, near))));
