// What belongs to the sheet and not to the part (#6): the frame with its zone letters, the title block, tables,
// tolerance frames, notes, scales, marks of the surface. Their numbers are no sizes; each is kept with the
// reason, so that the person can see it. Original code.

import { distance } from "./geometry.js";
import { boxOf, corners, middle, signOf } from "./read-texts.js";
import { scaleOf } from "./read-words.js";

const TITLE = /\b(?:TITLE|DWG|DRAWING (?:NO|NUMBER)|SCALE|SHEET|REV(?:ISION)?|MATERIAL|DRAWN|CHECKED|APPROVED|DATE|FINISH|SIZE|TOLERANCES?|UNLESS OTHERWISE|PART (?:NO|NUMBER|NAME)|NAME|WEIGHT|PROJECTION|DESIGNED|DIMENSIONS (?:ARE )?IN|QTY|COMPANY|SCHOOL)\b/i;

// The way in which most letters run, as degrees clockwise on the page.
export function wayOf(texts) {
  const by = new Map();
  let all = 0;
  for (const { text, along } of texts) {
    const way = Math.round((Math.atan2(along[1], along[0]) * 1800) / Math.PI) / 10;
    const key = Math.round(way);
    const entry = by.get(key) ?? { n: 0, sum: 0 };
    entry.n += text.trim().length;
    entry.sum += way * text.trim().length;
    all += text.trim().length;
    by.set(key, entry);
  }
  const best = [...by.values()].sort((a, b) => b.n - a.n)[0];
  return best && best.n > 0.5 * all ? best.sum / best.n : 0;
}

// Groups of level and upright lines that touch each other, without the long lines of the sheet's own frame.
function grids(lines, size) {
  const straight = lines.filter(([a, b]) => (Math.abs(a[0] - b[0]) < 0.4 || Math.abs(a[1] - b[1]) < 0.4) && distance(a, b) > 6 && distance(a, b) < 0.62 * Math.max(...size)).slice(0, 8000);
  const parent = straight.map((_, i) => i);
  const root = (i) => {
    let k = i;
    while (parent[k] !== k) k = parent[k] = parent[parent[k]];
    return k;
  };
  const boxes = straight.map(([a, b]) => boxOf([a, b]));
  const order = boxes.map((_, i) => i).sort((i, k) => boxes[i][0] - boxes[k][0]);
  let open = [];
  for (const i of order) {
    const o = boxes[i];
    open = open.filter((k) => boxes[k][2] >= o[0] - 0.6);
    for (const k of open) {
      const c = boxes[k];
      const crossing = (o[2] - o[0] > o[3] - o[1]) !== (c[2] - c[0] > c[3] - c[1]);
      if (crossing && c[1] <= o[3] + 0.6 && c[3] >= o[1] - 0.6) parent[root(i)] = root(k);
    }
    open.push(i);
  }
  const groups = new Map();
  straight.forEach((_, i) => {
    const r = root(i);
    if (!groups.has(r)) groups.set(r, []);
    groups.get(r).push(boxes[i]);
  });
  return [...groups.values()].map((list) => ({
    flats: list.filter((b) => b[3] - b[1] < 0.5),
    box: [Math.min(...list.map((b) => b[0])), Math.min(...list.map((b) => b[1])), Math.max(...list.map((b) => b[2])), Math.max(...list.map((b) => b[3]))],
    rows: new Set(list.filter((b) => b[3] - b[1] < 0.5).map((b) => Math.round(b[1] / 2))).size,
    posts: new Set(list.filter((b) => b[2] - b[0] < 0.5).map((b) => Math.round(b[0] / 2))).size,
  }));
}

const inBox = ([x, y], [a, b, c, d], more = 1) => x > a - more && x < c + more && y > b - more && y < d + more;

// {title: [boxes], tables: [boxes], rim: box or null}, in the upright coordinates of `up`.
function parts(runs, lines, page, up) {
  const all = boxOf([[0, 0], [page.width, 0], [page.width, page.height], [0, page.height]].map(up));
  const size = [all[2] - all[0], all[3] - all[1]];
  const words = runs.map((r) => ({ r, at: up(middle(r)), title: TITLE.test(r.text) }));
  const [title, tables, flats] = [[], [], []];
  // The pieces of the sheet's frame touch the title block, and would make one group of both.
  const edge = [0.06 * size[0], 0.06 * size[1]];
  const rimmed = ([a, b]) => (Math.abs(a[0] - b[0]) < 0.4 && (a[0] < all[0] + edge[0] || a[0] > all[2] - edge[0])) || (Math.abs(a[1] - b[1]) < 0.4 && (a[1] < all[1] + edge[1] || a[1] > all[3] - edge[1]));
  for (const g of grids(lines.map(([a, b]) => [up(a), up(b)]).filter((l) => !rimmed(l)), size)) {
    const [w, h] = [g.box[2] - g.box[0], g.box[3] - g.box[1]];
    if (w * h > 0.45 * size[0] * size[1]) continue;
    const inside = words.filter(({ at }) => inBox(at, g.box));
    if (inside.filter((x) => x.title).length >= 2) {
      title.push(g.box);
      flats.push(...g.flats);
    }
    else if (g.rows >= 4 && g.posts >= 3 && inside.length >= 6) tables.push(g.box);
  }
  // A title block can be made of pieces that do not touch: what lies between them, beside the rim, is in it too.
  const rim = rimOf(lines, up, all, size);
  // What lies between a title block and the sheet's frame belongs to it.
  for (const b of title) for (const i of [0, 1, 2, 3]) if (rim && Math.abs(b[i] - rim[i]) < 0.07 * size[i % 2]) b[i] = i < 2 ? Math.min(b[i], rim[i]) : Math.max(b[i], rim[i]);
  const low = title.filter((b) => b[3] > all[1] + 0.72 * size[1]);
  if (low.length > 1) title.push([Math.min(...low.map((b) => b[0])), Math.min(...low.map((b) => b[1])), Math.max(...low.map((b) => b[2])), Math.max(...low.map((b) => b[3]))]);
  if (!title.length) {
    // No lines around it: the words themselves, when enough of them stand together in a lower corner.
    const near = words.filter((x) => x.title && x.at[1] > all[1] + 0.7 * size[1]);
    if (near.length >= 3) title.push(boxOf(near.flatMap(({ r }) => corners(r).map(up))).map((v, i) => v + (i < 2 ? -6 : 6)));
  }
  // A block with steps: what has no line of the block above it stands in the free corner beside it.
  const inTitle = (at) => title.some((b) => inBox(at, b)) && (!flats.length || flats.some((f) => f[0] - 1 < at[0] && f[2] + 1 > at[0] && f[1] < at[1] + 1));
  return { inTitle, tables, rim, all, size };
}

// The sheet's frame: the longest lines, near the edge.
function rimOf(lines, up, all, size) {
  const long = lines.map(([a, b]) => [up(a), up(b)]).filter(([a, b]) => distance(a, b) > 0.8 * (Math.abs(a[0] - b[0]) > Math.abs(a[1] - b[1]) ? size[0] : size[1]) && (Math.abs(a[0] - b[0]) < 1 || Math.abs(a[1] - b[1]) < 1));
  const [level, upright] = [long.filter(([a, b]) => Math.abs(a[1] - b[1]) < 1).map(([a]) => a[1]), long.filter(([a, b]) => Math.abs(a[0] - b[0]) < 1).map(([a]) => a[0])];
  const inner = (list, from, to, sign) => {
    const near = list.filter((v) => sign * (v - from) < 0.12 * Math.abs(to - from));
    return near.length ? (sign > 0 ? Math.max(...near) : Math.min(...near)) : from;
  };
  return long.length < 3 ? null : [inner(upright, all[0], all[2], 1), inner(level, all[1], all[3], 1), inner(upright, all[2], all[0], -1), inner(level, all[3], all[1], -1)];
}

const NOTE = /^(?:NOTES?:?|\d{1,2}[.)] )/i;

const START = /^(\d{1,2})[.)](?: |$)/;

// A numbered list is a note as a whole: its numbers, its words, and the lines that go on below them. A list has a
// number 2 below a number 1 and so on, in one column, each with words behind it; or one number below the word NOTES.
function lists(runs) {
  const out = new Set();
  const same = (a, b) => a.along[0] * b.along[0] + a.along[1] * b.along[1] > 0.999 && Math.abs(a.size - b.size) < 0.15 * a.size;
  const behind = (r) => runs.filter((o) => o !== r && same(o, r) && Math.abs(o.y - r.y) < 0.2 * r.size && o.x0 > r.x1 && o.x0 - r.x1 < 4 * r.size).sort((a, b) => a.x0 - b.x0)[0];
  const heads = [];
  for (const r of runs) {
    const m = r.text.match(START);
    if (!m) continue;
    const words = m[0].length < r.text.length ? r : behind(r);
    if (words && /[A-Z]{2}/i.test(words.text)) heads.push({ r, words, n: Number(m[1]) });
  }
  const column = (a, b) => same(a.r, b.r) && Math.min(Math.abs(a.r.x0 - b.r.x0), Math.abs(a.words.x0 - b.words.x0)) < 0.8 * a.r.size;
  const titled = ({ r }) => runs.some((o) => /^(?:GENERAL )?NOTES?:?$/i.test(o.text) && same(o, r) && o.y > r.y && o.y - r.y < 3.5 * r.size && Math.abs(o.x0 - r.x0) < 6 * r.size);
  const listed = heads.filter((h) => titled(h) || heads.some((o) => Math.abs(o.n - h.n) === 1 && (o.n - h.n) * (h.r.y - o.r.y) > 0 && Math.abs(h.r.y - o.r.y) < 16 * h.r.size && column(h, o)));
  for (const { r, words } of listed) {
    out.add(r);
    // The whole line, also when it is in pieces; then line by line down, as long as they begin where the words began.
    let line = words;
    const left = words === r ? null : words.x0;
    for (let i = 0; i < 12 && line; i += 1) {
      const first = line;
      for (let piece = line; piece; piece = behind(piece)) out.add(piece);
      line = runs.filter((o) => !out.has(o) && same(o, r) && !START.test(o.text) && o.y < first.y - 0.8 * r.size && first.y - o.y < 2 * r.size
        && (left === null ? o.x0 > r.x0 - 0.3 * r.size && o.x0 < r.x0 + 3.5 * r.size : Math.abs(o.x0 - left) < 0.5 * r.size)).sort((a, b) => b.y - a.y)[0];
    }
  }
  return out;
}

// Gives each run that is no size its reason: "frame", "title", "table", "zone", "scale", "letter", "finish",
// "note". Returns {others: Map(run -> reason), views: scales of single views, scale: of the sheet}.
export function sheetOf({ runs, near, lines, page, way }) {
  const turn = (-way * Math.PI) / 180;
  const up = ([x, y]) => [x * Math.cos(turn) - y * Math.sin(turn), x * Math.sin(turn) + y * Math.cos(turn)];
  const { inTitle: titled, tables, rim, all, size } = parts(runs, lines, page, up);
  const others = new Map();
  const listed = lists(runs);
  const found = [];
  for (const r of runs) {
    const at = up(middle(r));
    const em = r.size;
    const scale = scaleOf(r.text);
    const inTitle = titled(at);
    if (scale && (inTitle || /SCALE|SIZE/i.test(r.text))) found.push({ ...scale, at: middle(r), title: inTitle, label: /SCALE|SIZE/i.test(r.text) });
    const edge = rim ? !inBox(at, rim, -0.2) : Math.min(at[0] - all[0], at[1] - all[1], all[2] - at[0], all[3] - at[1]) < 0.035 * Math.min(...size);
    if (inTitle) others.set(r, "title");
    else if (tables.some((b) => inBox(at, b))) others.set(r, "table");
    else if (edge) others.set(r, "zone");
    else if (r.frame?.cells > 1) others.set(r, "frame");
    else if (listed.has(r)) others.set(r, "note");
    else if (scale && /SCALE|SIZE/i.test(r.text)) others.set(r, "scale");
    else if (/^\(?-?[A-Z]{1,2}-?\)?$/.test(r.text)) others.set(r, "letter");
    else if (/^\d{1,3}$/.test(r.text) && round(near, r)) others.set(r, "letter");
    else if (/^[\d.]{1,4}$/.test(r.text) && check(near, r)) others.set(r, "finish");
    else if (NOTE.test(r.text) && /[A-Z]{3}/i.test(r.text) && !/HOLES|PLACES|PLCS/i.test(r.text)) others.set(r, "note");
    else if (em < 1) others.set(r, "note");
  }
  const block = found.filter((s) => s.title);
  const named = found.filter((s) => s.label);
  const one = (list) => (list.length && list.every((s) => Math.abs(s.of / s.to - list[0].of / list[0].to) < 1e-9) ? list[0] : null);
  const scale = one(block.filter((s) => s.label)) ?? one(block) ?? (block.length ? null : one(named));
  // Scales in the title block that do not agree: none of them is taken, and the page says so.
  const label = block.filter((s) => s.label);
  const unsure = scale ? [] : [...new Set((label.length ? label : block.length ? block : named).map((s) => s.text))];
  return { others, scale, unsure, views: named.filter((s) => !s.title && s !== scale) };
}

// A number alone in a circle is the number of a part or of a step.
const round = (near, r) => {
  const [x, y] = middle(r);
  return near.in([x - 1, y - 1, x + 1, y + 1]).some(({ arc }) => arc && arc.sweep > 6 && arc.radius < 2 * r.size && arc.radius > 0.6 * r.size && distance(arc.centre, [x, y]) < 0.4 * r.size);
};

// The sign of a surface: two slanted lines that meet at a point, beside the number.
const check = (near, r) => {
  const box = boxOf([r.corner(r.x0 - 1.5 * r.size, r.y - 1.6 * r.size), r.corner(r.x1 + 1.5 * r.size, r.y + 2.2 * r.size)]);
  const slant = near.in(box).filter((s) => s.line).map(({ line }) => [r.local(line[0]), r.local(line[1])].sort((a, b) => a[1] - b[1])).filter(([a, b]) => {
    const t = Math.abs((b[1] - a[1]) / (b[0] - a[0] || 1e-9));
    return t > 1.3 && t < 2.4 && b[1] - a[1] > 0.5 * r.size && b[1] - a[1] < 4 * r.size;
  });
  return slant.some(([a, b]) => slant.some(([c, d]) => (distance(a, c) < 0.6 || distance(b, d) < 0.6) && (b[0] - a[0]) * (d[0] - c[0]) < 0));
};

// The words of the runs in one tolerance frame, cell by cell, with the drawn signs: "⌖ Ø.010 A B".
export function frames(runs, others, near) {
  const groups = new Map();
  for (const r of runs) {
    if (others.get(r) !== "frame") continue;
    const { posts, low } = r.frame;
    const key = [r.corner(posts[0], low), r.corner(posts.at(-1), low)].flat().map((v) => Math.round(v / 2)).join();
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key).push(r);
  }
  return [...groups.values()].map((list) => {
    const [r] = list;
    const { posts, low, high } = r.frame;
    let read = true;
    const cells = posts.slice(1).map((x, i) => {
      const own = list.filter((o) => {
        const c = r.local(middle(o))[0];
        return c > posts[i] && c < x;
      }).map((o) => o.text).join(" ");
      if (own) return own;
      const sign = signOf(near, r, posts[i], x);
      if (!sign || sign === "?") read = false;
      return sign || "?";
    });
    return { r, text: read ? cells.join(" | ") : `${cells.join(" | ")} (tolerance, not read)`, corners: [r.corner(posts[0], low), r.corner(posts.at(-1), low), r.corner(posts.at(-1), high), r.corner(posts[0], high)] };
  });
}
