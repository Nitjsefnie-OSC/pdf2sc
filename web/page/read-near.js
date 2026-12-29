// Finds what lies near a place of a CAD page, and puts its lines and texts in an order of their own (#5, #8). Common
// practice: a grid of cells. Original code.

const CELL = 24;
// Finds what lies near a place without going through all of it.
export class Near {
  constructor() {
    this.cells = new Map();
  }
  static range([x0, y0, x1, y1]) {
    return [x0, y0, x1, y1].map((v) => Math.floor(v / CELL));
  }
  // A thing that covers very many cells is kept apart: no page can make this slow.
  add(thing, box) {
    const [a, b, c, d] = Near.range(box);
    if ((c - a + 1) * (d - b + 1) > 400) (this.large ??= []).push([thing, box]);
    else for (let x = a; x <= c; x += 1) for (let y = b; y <= d; y += 1) {
      const key = x * 65_536 + y;
      if (!this.cells.has(key)) this.cells.set(key, []);
      this.cells.get(key).push([thing, box]);
    }
  }
  in(box) {
    const [a, b, c, d] = Near.range(box);
    const out = new Set();
    const touches = (o) => o[0] <= box[2] && o[2] >= box[0] && o[1] <= box[3] && o[3] >= box[1];
    for (let x = a; x <= c; x += 1) for (let y = b; y <= d; y += 1) for (const [thing, o] of this.cells.get(x * 65_536 + y) ?? []) if (touches(o)) out.add(thing);
    for (const [thing, o] of this.large ?? []) if (touches(o)) out.add(thing);
    return [...out];
  }
}

export const boxOf = (points) => [Math.min(...points.map((p) => p[0])), Math.min(...points.map((p) => p[1])), Math.max(...points.map((p) => p[0])), Math.max(...points.map((p) => p[1]))];

// The same page whatever the order in which a program wrote its lines and texts, and from whichever end a line was drawn.
export function inOrder(content) {
  const less = (a, b) => {
    for (let i = 0; i < Math.min(a.length, b.length); i += 1) if (a[i] !== b[i]) return a[i] < b[i] ? -1 : 1;
    return a.length - b.length;
  };
  const sorted = (list, key) => list.map((x) => [key(x), x]).sort(([a], [b]) => less(a, b)).map(([, x]) => x);
  // Of a filled shape the corners keep their order; only the first one is chosen anew.
  const turned = (f) => {
    const first = f.reduce((best, p, i) => (less(p, f[best]) < 0 ? i : best), 0);
    return [...f.slice(first), ...f.slice(0, first)];
  };
  const lines = content.lines.map((l) => (less(l[0], l[1]) <= 0 ? l : Object.assign([...l], { 0: l[1], 1: l[0] })));
  return {
    ...content,
    lines: sorted(lines, ([a, b, dash]) => [...a, ...b, dash ? 1 : 0]),
    arcs: sorted(content.arcs, (a) => [...a.centre, a.radius, a.from, a.sweep, a.dash ? 1 : 0]),
    fills: sorted(content.fills.map(turned), (f) => f.flat()),
    texts: sorted(content.texts, (t) => [t.at[1], t.at[0], t.text]),
  };
}

// The page without what lies more than its own size outside of it: nobody sees that, and a place very far out would take
// all the time and memory. A line that goes on so far is cut there. The texts left out are counted (`unseen`).
export function onPage(content, { width, height }) {
  const far = Math.max(width, height);
  const box = [-far, -far, width + far, height + far];
  const on = (p) => [0, 1].every((i) => p[i] >= box[i] && p[i] <= box[i + 2]);
  const lines = content.lines.map((l) => (on(l[0]) && on(l[1]) ? l : clipped(l, box))).filter(Boolean);
  const arcs = content.arcs.filter(({ centre: [x, y], radius: r }) => r < 100 * far && x + r >= box[0] && x - r <= box[2] && y + r >= box[1] && y - r <= box[3]);
  const texts = content.texts.filter(({ at, along, width: w }) => on(at) && on([at[0] + along[0] * w, at[1] + along[1] * w]));
  return { ...content, lines, arcs, texts, fills: content.fills.filter((f) => f.every(on)), unseen: (content.unseen ?? 0) + content.texts.length - texts.length };
}

// The part of a line inside of a box, or null. Liang and Barsky's way: where it goes in and where it goes out.
export function clipped([a, b, ...more], box) {
  let [from, to] = [0, 1];
  for (const i of [0, 1]) {
    const d = b[i] - a[i];
    if (!Number.isFinite(d) || (d === 0 && !(a[i] >= box[i] && a[i] <= box[i + 2]))) return null;
    if (d === 0) continue;
    const [s, t] = [(box[i] - a[i]) / d, (box[i + 2] - a[i]) / d];
    from = Math.max(from, Math.min(s, t));
    to = Math.min(to, Math.max(s, t));
  }
  // Rounding cannot bring an end outside again.
  const at = (s) => [0, 1].map((i) => Math.min(box[i + 2], Math.max(box[i], a[i] + (b[i] - a[i]) * s)));
  return from < to ? [at(from), at(to), ...more] : null;
}

// Lines and arcs by their place. Each: {line: [a, b]} or {arc}. `arrows`: the corners and the middles of the sides of
// what can be a filled arrow, because a line can end at its back. `outlined(line)`: is it a side of a filled triangle? `fills`: the filled shapes.
// `opaque`: the boxes that nobody looks into (opaque.js).
export function shapesNear({ lines, arcs, fills = [], opaque = [] }) {
  const near = new Near();
  near.opaque = opaque;
  near.arrows = new Near();
  for (const f of fills) if (f.length === 3 || f.length === 4) for (const [i, p] of f.entries()) {
    const q = f[(i + 1) % f.length];
    for (const at of [p, [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2]]) near.arrows.add(at, [...at, ...at]);
  }
  near.fills = new Near();
  for (const f of fills) near.fills.add(f, boxOf(f));
  const heads = new Near();
  for (const f of fills) if (f.length === 3) for (const p of f) heads.add({ f, p }, [...p, ...p]);
  near.outlined = (line) => {
    const [at, to] = [line[0], line[1]].map((e) => heads.in([e[0] - 0.1, e[1] - 0.1, e[0] + 0.1, e[1] + 0.1]));
    return at.some((a) => to.some((b) => a.f === b.f && a.p !== b.p));
  };
  for (const line of lines) near.add({ line }, boxOf([line[0], line[1]]));
  for (const arc of arcs) {
    const { centre: [x, y], radius: r } = arc;
    near.add({ arc }, [x - r, y - r, x + r, y + r]);
  }
  return near;
}
