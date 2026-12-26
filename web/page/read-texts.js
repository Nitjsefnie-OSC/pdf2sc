// Puts the texts of a CAD page together as a person sees them (#6): pieces on one line, signs that are drawn as
// lines (Ø, °, ±, depth), two limits above each other, a fraction with its bar, a box around a number. What the
// signs look like: common practice; their shapes were measured on drawings, not copied. Original code.

import { distance } from "./geometry.js";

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

// Lines and arcs by their place. Each: {line: [a, b]} or {arc}. `arrows`: the corners and the middles of the sides of
// what can be a filled arrow, because a line can end at its back.
export function shapesNear({ lines, arcs, fills = [] }) {
  const near = new Near();
  near.arrows = new Near();
  for (const f of fills) if (f.length === 3 || f.length === 4) for (const [i, p] of f.entries()) {
    const q = f[(i + 1) % f.length];
    for (const at of [p, [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2]]) near.arrows.add(at, [...at, ...at]);
  }
  for (const line of lines) near.add({ line }, boxOf([line[0], line[1]]));
  for (const arc of arcs) {
    const { centre: [x, y], radius: r } = arc;
    near.add({ arc }, [x - r, y - r, x + r, y + r]);
  }
  return near;
}

// A run of letters has its own axes: x along the letters, y up. `corner(x, y)` is a point of the page.
function run(item, i) {
  const [cos, sin] = item.along;
  const local = ([x, y]) => [x * cos + y * sin, x * sin - y * cos];
  const [x0, y] = local(item.at);
  return { from: [i], text: item.text.trim(), along: item.along, size: item.height, x0, x1: x0 + item.width, y, local, signs: 0, corner: (u, v) => [u * cos + v * sin, u * sin - v * cos] };
}

export const corners = (r, more = 0) => [r.corner(r.x0 - more, r.low - more), r.corner(r.x1 + more, r.low - more), r.corner(r.x1 + more, r.high + more), r.corner(r.x0 - more, r.high + more)];
export const middle = (r) => r.corner((r.x0 + r.x1) / 2, (r.low + r.high) / 2);

// What is drawn between u0 and u1 on the line of this run: a sign, "" for nothing, "?" for something unknown.
function signIn(near, r, u0, u1) {
  const em = r.size;
  const [low, high] = [r.y - 0.3 * em, r.y + 1.1 * em];
  const box = boxOf([r.corner(u0, low), r.corner(u1, low), r.corner(u1, high), r.corner(u0, high)]);
  const inside = (p) => p[0] >= u0 && p[0] <= u1 && p[1] >= low && p[1] <= high;
  const lines = [];
  const rounds = [];
  for (const { line, arc } of near.in(box)) {
    if (line) {
      const [a, b] = [r.local(line[0]), r.local(line[1])];
      if (inside(a) && inside(b)) lines.push([a, b]);
    } else {
      const c = r.local(arc.centre);
      if (arc.radius < 0.7 * em && inside(c) && arc.sweep > 2.5) rounds.push({ c, r: arc.radius, sweep: arc.sweep });
    }
  }
  return name(lines, rounds, r.y, em);
}

function name(lines, rounds, base, em) {
  if (!lines.length && !rounds.length) return "";
  const long = lines.map(([a, b]) => ({ a, b, l: distance(a, b), mid: [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2], flat: Math.abs(a[1] - b[1]) < 0.08 * em, steep: Math.abs(a[0] - b[0]) < 0.08 * em })).filter(({ l }) => l > 0.12 * em);
  const round = rounds.find((o) => o.r > 0.18 * em);
  if (round) {
    const through = long.filter(({ mid, l }) => distance(mid, round.c) < 0.45 * round.r && l > 1.5 * round.r);
    if (through.some((o) => o.flat) && through.some((o) => o.steep)) return "⌖";
    return through.some((o) => !o.flat && !o.steep) ? "Ø" : "?";
  }
  if (rounds.length) return rounds.some((o) => o.c[1] > base + 0.4 * em) && !long.length ? "°" : "?";
  const [flat, steep, slant] = [long.filter((o) => o.flat), long.filter((o) => o.steep), long.filter((o) => !o.flat && !o.steep)];
  if (flat.length && steep.length && !slant.length) {
    const [s] = steep;
    const [low, high] = [Math.min(s.a[1], s.b[1]), Math.max(s.a[1], s.b[1])];
    const across = flat.some((o) => o.mid[1] > low + 0.25 * s.l && o.mid[1] < high - 0.25 * s.l);
    if (steep.length === 1 && across && flat.some((o) => o.mid[1] <= low + 0.1 * em)) return "±";
    if (steep.length === 1 && flat.length === 1 && Math.abs(flat[0].mid[1] - low) < 0.1 * em) return "⟂";
    if (steep.length === 2 && flat.length === 1 && flat[0].mid[1] < base + 0.4 * em) return "⌴";
    if (steep.length === 2 && flat.length === 2) return "□";
  }
  if (flat.length === 1 && steep.length === 1 && slant.length === 2 && flat[0].mid[1] > steep[0].mid[1] && steep[0].l > 0.45 * em) {
    const foot = Math.min(steep[0].a[1], steep[0].b[1]);
    if (slant.every((o) => Math.abs(Math.min(o.a[1], o.b[1]) - foot) < 0.1 * em)) return "↧";
  }
  if (slant.length === 2 && !flat.length && !steep.length) {
    const down = slant.map((o) => (o.a[1] < o.b[1] ? o.a : o.b));
    if (distance(...down) < 0.12 * em) return "⌵";
  }
  // Only level or only upright: the end of a dimension line, or an edge.
  if (!slant.length && !(flat.length && steep.length)) return "";
  return "?";
}

// Is there an upright line between two pieces, as in a tolerance frame or a table?
function parted(near, r, u0, u1) {
  const v = r.y + 0.35 * r.size;
  const box = boxOf([r.corner(u0, v), r.corner(u1, v)]);
  return near.in(box).some(({ line }) => {
    if (!line) return false;
    const [a, b] = [r.local(line[0]), r.local(line[1])];
    return Math.abs(a[0] - b[0]) < 0.05 * r.size && Math.abs(a[1] - b[1]) > 1.1 * r.size && a[0] >= u0 - 0.1 && a[0] <= u1 + 0.1 && Math.min(a[1], b[1]) < v && Math.max(a[1], b[1]) > v;
  });
}

// pdf.js can give two cells of a frame as one text, "0.02 A": it is cut where the upright lines stand.
function cells(near, r) {
  const words = r.text.split(/ +/);
  if (words.length < 2) return [r];
  const v = r.y + 0.35 * r.size;
  const posts = near.in(boxOf([r.corner(r.x0, v), r.corner(r.x1, v)])).filter((s) => s.line).map(({ line }) => [r.local(line[0]), r.local(line[1])])
    .filter(([a, b]) => Math.abs(a[0] - b[0]) < 0.05 * r.size && Math.abs(a[1] - b[1]) > 1.1 * r.size && a[0] > r.x0 && a[0] < r.x1).map(([a]) => a[0]).sort((a, b) => a - b).filter((x, i, all) => i === 0 || x - all[i - 1] > 0.5);
  if (posts.length !== words.length - 1) return [r];
  const e = 0.2 * r.size;
  return words.map((text, i) => ({ ...r, from: [...r.from], text, x0: i ? posts[i - 1] + e : r.x0, x1: i < posts.length ? posts[i] - e : r.x1 }));
}

const append = (r, sign, next, gap) => {
  r.text += sign === "°" ? "°" : sign ? ` ${sign}` : gap > 0.13 * r.size ? " " : "";
  r.text += next.text;
  r.x1 = next.x1;
  r.from.push(...next.from);
  r.signs += (sign ? 1 : 0) + next.signs;
};

// The pieces on one line in one direction become one run.
function join(runs, near) {
  const out = [];
  for (const r of runs) {
    const last = out.at(-1);
    const gap = last ? r.x0 - last.x1 : Infinity;
    const em = Math.max(r.size, last?.size ?? 0);
    if (!last || Math.abs(r.y - last.y) > 0.12 * em || Math.min(r.size, last.size) < 0.7 * em || gap < -0.4 * em || gap > 2.2 * em || parted(near, last, last.x1, r.x0)) {
      out.push(r);
      continue;
    }
    const sign = gap > 0.15 * em ? signIn(near, last, last.x1 - 0.12 * em, r.x0 + 0.12 * em) : "";
    if (sign || gap < 0.6 * em) append(last, sign, r, gap);
    else out.push(r);
  }
  return out;
}

const NUMBER = String.raw`(?:\d+[.,]\d+|[.,]\d+|\d+)`;
const SIGNED = new RegExp(`^[+-] ?${NUMBER}$|^0$|^[.,]0+$|^0[.,]0+$`);
const PLAIN = new RegExp(`^(?:Ø ?)?${NUMBER}$`);
const read = (s) => Number(s.replace(/^[^\d.,]+/, "").replace(",", "."));

// Two pieces above each other: the two limits beside a size, the two limits of a size, or a fraction.
function stack(runs, near) {
  const gone = new Set();
  const places = new Near();
  const at = (r) => boxOf([r.corner(r.x0, r.y), r.corner(r.x1, r.y + 0.7 * r.size)]);
  for (const r of runs) places.add(r, at(r));
  const close = (r) => {
    const [a, b, c, d] = at(r);
    const e = 2 * r.size;
    return places.in([a - e, b - e, c + e, d + e]).filter((o) => o !== r && !gone.has(o) && o.along[0] * r.along[0] + o.along[1] * r.along[1] > 0.999);
  };
  for (const up of runs) {
    if (gone.has(up) || up.stack) continue;
    const signed = SIGNED.test(up.text);
    if (!signed && !PLAIN.test(up.text)) continue;
    for (const down of close(up)) {
      const [em, away] = [up.size, up.y - down.y];
      const over = Math.min(up.x1, down.x1) - Math.max(up.x0, down.x0);
      if (away < 0.6 * em || away > 2 * em || over < 0.5 * Math.min(up.x1 - up.x0, down.x1 - down.x0) || Math.abs(up.size - down.size) > 0.2 * em || down.stack) continue;
      const bar = /^\d+$/.test(up.text) && /^\d+$/.test(down.text) && Number(up.text) < Number(down.text) && away < 1.7 * em && hasBar(near, up, down);
      const both = signed && SIGNED.test(down.text) && /[+-]/.test(up.text + down.text);
      const limits = !both && PLAIN.test(up.text) && /^[\d.,]+$/.test(down.text) && /[.,]/.test(up.text) && /[.,]/.test(down.text) && Math.abs(read(up.text) - read(down.text)) < 0.1 * read(up.text) && away < 1.6 * em && !inRows(near, up, down);
      if (!bar && !both && !limits) continue;
      const [x0, x1] = [Math.min(up.x0, down.x0), Math.max(up.x1, down.x1)];
      let host = close(up).concat(close(down)).find((h) => h !== up && h !== down && h.y < up.y - 0.1 * em && h.y > down.y + 0.1 * em && x0 - h.x1 > -0.3 * em && x0 - h.x1 < 1.2 * em);
      if (host && bar && !/\d$/.test(host.text)) continue;
      // 60 and then 60.1 over 59.9 are two texts: one number is never written into another one.
      if (limits && /[\d.,]$/.test(host?.text ?? "")) host = undefined;
      gone.add(down);
      if (both && !host) {
        // The number that they belong to stands farther away (read-beside.js).
        up.from.push(...down.from);
        Object.assign(up, { text: `${up.text} ${down.text}`, stack: true, x0, x1, y: (up.y + down.y) / 2, low: down.y - 0.1 * em, high: up.y + 0.8 * em });
        break;
      }
      const target = host ?? up;
      target.from.push(...down.from, ...(host ? up.from : []));
      if (host) gone.add(up);
      if (bar) target.text = host ? `${host.text} ${up.text}/${down.text}` : `${up.text}/${down.text}`;
      else if (both) target.limits = [up.text, down.text];
      else {
        target.text = host ? `${host.text}${up.text}` : up.text;
        target.pair = [up.text.replace(/^Ø ?/, ""), down.text];
      }
      Object.assign(target, { stack: true, x0: host ? host.x0 : x0, x1, y: host ? host.y : (up.y + down.y) / 2, low: down.y - 0.1 * em, high: up.y + 0.8 * em });
      const after = close(target).find((n) => n !== host && Math.abs(n.y - target.y) < 0.12 * em && n.x0 - x1 > -0.3 * em && n.x0 - x1 < em);
      if (after && !after.stack) {
        gone.add(after);
        target.after = after.text;
        target.from.push(...after.from);
        target.x1 = after.x1;
      }
      break;
    }
  }
  return runs.filter((r) => !gone.has(r));
}

// Two numbers in two rows, each at a dimension line of its own, are two sizes and not two limits: one of the lines lies
// between them, the other one below the lower number, above the upper one, or beside one of them. A bar between two
// limits has no arrows, and limits above and below their line have only that one.
function inRows(near, up, down) {
  const em = up.size;
  const [v0, v1] = [down.y + 0.7 * down.size, up.y - 0.02 * em];
  const [u0, u1] = [Math.max(up.x0, down.x0), Math.min(up.x1, down.x1)];
  const all = near.in(boxOf([up.corner(u0 - em, down.y - 1.1 * em), up.corner(u1 + em, down.y - 1.1 * em), up.corner(u1 + em, up.y + 1.9 * em), up.corner(u0 - em, up.y + 1.9 * em)]))
    .filter((s) => s.line).map(({ line }) => [up.local(line[0]), up.local(line[1])].sort((p, q) => p[0] - q[0])).filter(([a, b]) => Math.abs(a[1] - b[1]) < 0.1);
  const between = all.filter(([a, b]) => a[1] > v0 && a[1] < v1 && Math.min(u1, b[0]) - Math.max(u0, a[0]) > 0.5 * (u1 - u0));
  const own = ([a, b]) => a[1] > down.y - 1.1 * em && a[1] < up.y + 1.9 * em && b[0] > u0 - em && a[0] < u1 + em && between.every(([c]) => Math.abs(c[1] - a[1]) > 0.5);
  return between.some((l) => arrowed(near, up, whole(near, up, l))) && all.some((l) => own(l) && arrowed(near, up, whole(near, up, l)));
}

// A level line with the pieces that go on from its ends: the part under a number is often drawn for itself.
function whole(near, r, [a, b]) {
  const ends = [a, b];
  for (const i of [0, 1]) {
    for (let step = 0; step < 4; step += 1) {
      const [x, y] = ends[i];
      const next = near.in(boxOf([r.corner(x, y), r.corner(x, y)]).map((v, k) => v + (k < 2 ? -0.8 : 0.8))).filter((s) => s.line)
        .map(({ line }) => [r.local(line[0]), r.local(line[1])].sort((p, q) => p[0] - q[0]))
        .find(([p, q]) => Math.abs(p[1] - y) < 0.3 && Math.abs(q[1] - y) < 0.3 && Math.abs([q, p][i][0] - x) < 0.8 && Math.abs(q[0] - p[0]) > 0.8);
      if (!next) break;
      ends[i] = next[i];
    }
  }
  return ends;
}

// Is there an arrow on the level line a-b: the corner of a filled one, or a short slanted line of an open one or a slash?
function arrowed(near, r, [a, b]) {
  const box = boxOf([r.corner(a[0], a[1]), r.corner(b[0], b[1])]).map((v, i) => v + (i < 2 ? -0.8 : 0.8));
  const on = ([x, y]) => Math.abs(y - a[1]) < 0.8 && x > a[0] - 0.8 && x < b[0] + 0.8;
  return near.arrows.in(box).some((p) => on(r.local(p))) || near.in(box).some(({ line }) => {
    if (!line || distance(line[0], line[1]) > 25) return false;
    const [p, q] = [r.local(line[0]), r.local(line[1])];
    return Math.abs(p[0] - q[0]) > 0.5 && crosses(p, q, a, b);
  });
}

// Does the line p-q touch or cross the level line a-b?
function crosses(p, q, a, b) {
  const [low, high] = p[1] < q[1] ? [p, q] : [q, p];
  if (high[1] - low[1] < 0.5 || low[1] > a[1] + 0.8 || high[1] < a[1] - 0.8) return false;
  const x = low[0] + ((high[0] - low[0]) * Math.min(1, Math.max(0, (a[1] - low[1]) / (high[1] - low[1]))));
  return x > a[0] - 0.8 && x < b[0] + 0.8;
}

// Nothing touches or crosses the bar of a fraction. A dimension line goes to its arrows and to other lines.
function hasBar(near, up, down) {
  const [v0, v1] = [down.y + 0.5 * down.size, up.y + 0.1 * up.size];
  const [u0, u1] = [Math.min(up.x0, down.x0), Math.max(up.x1, down.x1)];
  return near.in(boxOf([up.corner(u0, v0), up.corner(u1, v1)])).some(({ line }) => {
    if (!line) return false;
    const [a, b] = [up.local(line[0]), up.local(line[1])].sort((p, q) => p[0] - q[0]);
    return Math.abs(a[1] - b[1]) < 0.1 && a[1] > v0 && a[1] < v1 && a[0] < u0 + 0.3 * up.size && b[0] > u1 - 0.3 * up.size && b[0] - a[0] < 2 * (u1 - u0) + up.size
      && !near.in(boxOf([line[0], line[1]]).map((v, i) => v + (i < 2 ? -0.8 : 0.8))).some((o) => o.line && o.line !== line && crosses(up.local(o.line[0]), up.local(o.line[1]), a, b))
      && !line.slice(0, 2).some(([x, y]) => near.arrows.in([x - 0.8, y - 0.8, x + 0.8, y + 0.8]).length);
  });
}

// The box that is drawn around a run: {cells, x0, x1, low, high}, or null. One cell: a basic size or a datum.
function frame(near, r) {
  const em = r.size;
  const v = r.y + 0.35 * em;
  const lines = near.in(boxOf([r.corner(r.x0 - 1.5 * em, r.y - 1.2 * em), r.corner(r.x1 + 1.5 * em, r.y + 2 * em)])).filter((s) => s.line).map(({ line }) => [r.local(line[0]), r.local(line[1])]);
  const flat = lines.filter(([a, b]) => Math.abs(a[1] - b[1]) < 0.3 && Math.min(a[0], b[0]) < r.x0 + 0.1 * em && Math.max(a[0], b[0]) > r.x1 - 0.1 * em);
  const above = flat.map(([a]) => a[1]).filter((y) => y > v + 0.3 * em && y < r.y + 1.9 * em).sort((a, b) => a - b)[0];
  const below = flat.map(([a]) => a[1]).filter((y) => y < r.y + 0.05 * em && y > r.y - 1.1 * em).sort((a, b) => b - a)[0];
  if (above === undefined || below === undefined) return null;
  // The posts end at both lines. From the cell of this text to both sides, as far as both lines go on.
  const wide = near.in(boxOf([r.corner(r.x0 - 12 * em, below), r.corner(r.x1 + 12 * em, above)])).filter((s) => s.line).map(({ line }) => [r.local(line[0]), r.local(line[1])]);
  const steep = wide.filter(([a, b]) => Math.abs(a[0] - b[0]) < 0.3 && Math.abs(Math.min(a[1], b[1]) - below) < 0.6 && Math.abs(Math.max(a[1], b[1]) - above) < 0.6).map(([a]) => a[0]).sort((a, b) => a - b);
  const all = steep.filter((x, i) => i === 0 || x - steep[i - 1] > 1);
  const drawn = (y, u0, u1) => wide.some(([a, b]) => Math.abs(a[1] - y) < 0.3 && Math.abs(b[1] - y) < 0.3 && Math.min(a[0], b[0]) < u0 + 1 && Math.max(a[0], b[0]) > u1 - 1);
  const joined = (u0, u1) => drawn(above, u0, u1) && drawn(below, u0, u1);
  let [i, k] = [all.findLastIndex((x) => x < r.x0 + 0.3 * em), all.findIndex((x) => x > r.x1 - 0.3 * em)];
  if (i < 0 || k < 0 || k <= i || !joined(all[i], all[k])) return null;
  while (i > 0 && joined(all[i - 1], all[i])) i -= 1;
  while (k < all.length - 1 && joined(all[k], all[k + 1])) k += 1;
  const posts = all.slice(i, k + 1);
  return { cells: posts.length - 1, posts, x0: posts[0], x1: posts.at(-1), low: below, high: above };
}

// The same text twice on one place is a bold letter of some programs: it is taken once.
export function once(texts) {
  const seen = new Near();
  return texts.filter(({ text, at }) => {
    const spot = [...at, ...at];
    if (seen.in(spot.map((v, i) => v + (i < 2 ? -0.6 : 0.6))).includes(text)) return false;
    seen.add(text, spot);
    return true;
  });
}

// All runs of the page with their frames. A run: {text, x0, x1, y, low, high, size, along, limits, pair, frame...};
// `from`: which of the texts are in it, so that at the end each one can be accounted for (read.js).
export function runsOf(texts, near) {
  const ways = new Map();
  for (const [i, item] of texts.entries()) {
    const way = Math.round((Math.atan2(item.along[1], item.along[0]) * 180) / Math.PI);
    if (!ways.has(way)) ways.set(way, []);
    ways.get(way).push(...cells(near, run(item, i)));
  }
  const all = [];
  for (const group of ways.values()) {
    // Lines of text from top to bottom, each from its first letter on.
    group.sort((a, b) => b.y - a.y);
    let line = [];
    const lines = [line];
    for (const r of group) {
      if (line.length && line[0].y - r.y > 0.12 * r.size) lines.push(line = []);
      line.push(r);
    }
    for (const l of lines) all.push(...join(l.sort((a, b) => a.x0 - b.x0), near));
  }
  // A sign that is drawn before the first letter. One that is not known is no reason to be sure (`odd`).
  const first = (r) => {
    const sign = () => signIn(near, r, r.x0 - 1.7 * r.size, r.x0 + 0.1 * r.size);
    const put = (before) => {
      r.text = `${before}${r.text}`;
      r.x0 -= 1.2 * r.size;
      r.signs += 1;
    };
    const before = /^[\d.,(]/.test(r.text) ? sign() : "";
    if (["Ø", "□", "↧", "⌵", "⌴", "±"].includes(before)) put(before);
    r.odd = before === "?";
    // Before a Ø there can be one more: a counterbore, a countersink.
    const more = /^Ø/.test(r.text) ? sign() : "";
    if (["⌵", "⌴"].includes(more)) put(more);
  };
  for (const r of all) {
    first(r);
    if (/\d$/.test(r.text) && signIn(near, r, r.x1 - 0.15 * r.size, r.x1 + 0.5 * r.size) === "°") {
      r.text += "°";
      r.x1 += 0.35 * r.size;
    }
    Object.assign(r, { low: r.y - 0.1 * r.size, high: r.y + 0.8 * r.size });
  }
  const out = stack(all, near);
  // One sign before two limits stands at the middle of both.
  for (const r of out) if (r.pair && !/^Ø/.test(r.text)) first(r);
  for (const r of out) r.frame = frame(near, r);
  return out;
}

// The sign that is drawn in a cell of a frame, for the words of a tolerance.
export const signOf = (near, r, u0, u1) => signIn(near, r, u0 + 0.5, u1 - 0.5);
