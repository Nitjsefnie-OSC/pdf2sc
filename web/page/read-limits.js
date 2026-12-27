// Two texts above each other on a CAD page (#6): the two limits beside a size, the two limits of a size, or a fraction;
// or two sizes in rows close together (#23), which stay two. Which number stands at which dimension line is decided by
// their places. Common practice of dimensioning; the distances were chosen on our own drawings. Original code.

import { distance } from "./geometry.js";
import { SIGNED } from "./read-level.js";
import { boxOf, Near } from "./read-near.js";

const NUMBER = String.raw`(?:\d+[.,]\d+|[.,]\d+|\d+)`;
const PLAIN = new RegExp(`^(?:Ø ?)?${NUMBER}$`);
const read = (s) => Number(s.replace(/^[^\d.,]+/, "").replace(",", "."));

// Two pieces above each other: the two limits beside a size, the two limits of a size, or a fraction.
export function stack(runs, near) {
  const gone = new Set();
  const pairs = limitsOf(runs, near);
  const places = new Near();
  const at = (r) => boxOf([r.corner(r.x0, r.y), r.corner(r.x1, r.y + 0.7 * r.size)]);
  for (const r of runs) places.add(r, at(r));
  const close = (r) => {
    const [a, b, c, d] = at(r);
    const e = WIDEST * r.size;
    return places.in([a - e, b - e, c + e, d + e]).filter((o) => o !== r && !gone.has(o) && o.along[0] * r.along[0] + o.along[1] * r.along[1] > 0.999);
  };
  for (const up of runs) {
    if (gone.has(up) || up.stack) continue;
    const signed = SIGNED.test(up.text);
    if (!signed && !PLAIN.test(up.text)) continue;
    // The nearest one first: of rows close together each keeps its own two limits.
    for (const down of close(up).sort((a, b) => Math.abs(up.y - a.y) - Math.abs(up.y - b.y))) {
      const [em, away] = [up.size, up.y - down.y];
      const over = Math.min(up.x1, down.x1) - Math.max(up.x0, down.x0);
      const limits = pairs.get(up) === down;
      if (away < 0.6 * em || (away > 2 * em && !limits) || over < 0.5 * Math.min(up.x1 - up.x0, down.x1 - down.x0) || Math.abs(up.size - down.size) > 0.2 * em || down.stack) continue;
      const bar = /^\d+$/.test(up.text) && /^\d+$/.test(down.text) && Number(up.text) < Number(down.text) && away < 1.7 * em ? barOf(near, up, down) : "";
      const both = signed && SIGNED.test(down.text) && /[+-]/.test(up.text + down.text);
      if (!bar && !both && !limits) continue;
      const [x0, x1] = [Math.min(up.x0, down.x0), Math.max(up.x1, down.x1)];
      // What has limits of its own takes no more: what stood behind them would be lost (#47).
      const before = [...new Set(close(up).concat(close(down)))].filter((h) => h !== up && h !== down && !h.stack && x0 - h.x1 > -0.3 * em && x0 - h.x1 < 1.2 * em);
      let host = before.find((h) => h.y < up.y - 0.1 * em && h.y > down.y + 0.1 * em);
      if (!host && both) {
        // The size can also stand on the line of one of its limits (#61). With a number on both lines nobody knows whose they are.
        const level = before.filter((h) => /\d/.test(h.text) && !SIGNED.test(h.text) && [up, down].some((o) => Math.abs(h.y - o.y) < 0.12 * em));
        if (level.length === 1) {
          [host] = level;
          host.row = { low: host.y - 0.1 * host.size, high: host.y + 0.8 * host.size }; // of the number alone (read-join.js)
        }
      }
      if (host && bar && !/\d$/.test(host.text)) continue;
      // 60 and then 60.1 over 59.9 are two texts: one number is never written into another one.
      if (limits && !both && /[\d.,]$/.test(host?.text ?? "")) host = undefined;
      gone.add(down);
      if (both && !host) {
        // The number that they belong to stands farther away (read-beside.js).
        up.from.push(...down.from);
        Object.assign(up, { text: `${up.text} ${down.text}`, stack: true, x0, x1, y: (up.y + down.y) / 2, low: down.y - 0.1 * em, high: up.y + 0.8 * em });
        break;
      }
      const target = host ?? up;
      target.from = [...new Set([...target.from, ...down.from, ...(host ? up.from : [])])];
      if (host) gone.add(up);
      if (bar) target.crossed = bar === "crossed";
      if (bar) target.text = host ? `${host.text} ${up.text}/${down.text}` : `${up.text}/${down.text}`;
      else if (both) target.limits = [up.text, down.text];
      else {
        target.text = host ? `${host.text}${up.text}` : up.text;
        target.pair = [up.text.replace(/^Ø ?/, ""), down.text];
        target.vague = up.vague;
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

const WIDEST = 2.2; // of the letters: two limits around a line; right above each other they are nearer
const DIGITS = 0.72; // the height of a digit, of the size of its letters
const parallel = (a, b) => a.along[0] * b.along[0] + a.along[1] * b.along[1] > 1 - 1e-6;
// A number that can have a dimension line of its own, with its count, its sign and what stands behind it.
const SIZED = /^[([]?(?:\d+ ?[X×] ?)?(?:Ø|SØ|SR|R|□)? ?[\d.,]*\d/i;

// Could these two be the upper and the lower limit of one size, by their texts and places alone?
function alike(up, down) {
  const [em, away] = [up.size, up.y - down.y];
  const over = Math.min(up.x1, down.x1) - Math.max(up.x0, down.x0);
  return away >= 0.6 * em && away < WIDEST * em && over >= 0.5 * Math.min(up.x1 - up.x0, down.x1 - down.x0) && Math.abs(em - down.size) <= 0.2 * em && parallel(up, down)
    && PLAIN.test(up.text) && /^[\d.,]+$/.test(down.text) && /[.,]/.test(up.text) && /[.,]/.test(down.text) && Math.abs(read(up.text) - read(down.text)) < 0.1 * read(up.text);
}

// Which numbers are the two limits of one size: Map(upper -> lower). Two limits stand right above each other, or above
// and below one dimension line. Two numbers with a dimension line between them are two sizes when one of them has a line
// for itself. A line at which another number stands is never that. When a number could also belong to another size, all
// of these numbers get the texts of the others (`vague`), and the page asks for a look.
function limitsOf(runs, near) {
  const numbers = runs.filter((r) => SIZED.test(r.text) && !SIGNED.test(r.text)).map((r) => ({ ...r, r }));
  const places = new Near();
  const at = (r, e = 0) => boxOf([r.corner(r.x0 - e, r.y - e), r.corner(r.x1 + e, r.y - e), r.corner(r.x1 + e, r.y + e), r.corner(r.x0 - e, r.y + e)]);
  for (const n of numbers) places.add(n, at(n));
  const known = new Map();
  const linesOf = (n) => known.get(n) ?? known.set(n, linesAt(near, n)).get(n);
  const same = (a, b) => Math.abs(a.y - b.y) < 0.5 && a.from < b.to && b.from < a.to;
  // The numbers that are none of these two and stand at this line, in the same dimension: not farther away, or as far over
  // it as the upper one stands over its line (`usual`). One below it that stands so over the next line belongs there.
  const over = (n, y, gap, usual) => n.y > y && Math.abs(gap - usual) < 0.1;
  const stands = (gap, n, line, usual) => over(n, line.y, gap, usual) || (gap < line.gap + 0.1 && (n.y > line.y || !linesOf(n).some((l) => !same(l, line) && over(n, l.y, l.gap, usual))));
  const has = (line, up, down, usual) => {
    const e = 1.5 * up.size;
    const box = boxOf([up.corner(line.from - e, line.y - e), up.corner(line.to + e, line.y - e), up.corner(line.to + e, line.y + e), up.corner(line.from - e, line.y + e)]);
    return places.in(box).filter((n) => n !== up && n !== down && parallel(n, up) && linesOf(n)[0] && same(linesOf(n)[0], line) && stands(linesOf(n)[0].gap, n, line, usual) && !chained(near, line, n, up));
  };
  const found = [];
  const mark = (...list) => {
    for (const n of list) n.r.vague = [...new Set([...(n.r.vague ?? []), ...list.filter((o) => o !== n).map((o) => o.r.text)])];
  };
  for (const up of numbers) for (const down of places.in(at(up, (WIDEST + 0.1) * up.size))) {
    if (!alike(up, down)) continue;
    const [low, high] = [down.y + DIGITS * down.size, up.y];
    const wide = Math.min(up.x1, down.x1) - Math.max(up.x0, down.x0);
    const between = linesOf(up).filter((l) => l.y > low - 0.02 * up.size && l.y < high - 0.02 * up.size && Math.min(l.to, up.x1, down.x1) - Math.max(l.from, up.x0, down.x0) > 0.5 * wide);
    const away = (up.y - down.y) / up.size;
    if (!between.length && away >= 1.6) continue;
    if (!between.length) {
      // Limits right above each other have the space of two lines of text between them, about 0.4 of a letter.
      found.push({ up, down, cost: 0.25 + Math.abs((high - low) / up.size - 0.4) });
      continue;
    }
    // Each of the two at the line between them, or one of them at a line of its own.
    const [line] = between;
    const gaps = [up.y - line.y, line.y - low].map((v) => v / up.size);
    const even = Math.abs(gaps[0] - gaps[1]) < 0.15;
    if (away >= 1.6 && !even) continue;
    let [own, other, shared] = [Infinity, Infinity, []];
    for (const [i, n] of [up, down].entries()) for (const l of linesOf(n)) {
      if (between.some((m) => same(m, l)) || (i ? l.y > low : l.y < high)) continue;
      const others = has(l, up, down, gaps[0]);
      // On one drawing the numbers stand equally far from their lines: then this is a line of its own like the one between.
      const usual = Math.abs(l.gap - gaps[1 - i]) < 0.12;
      if (others.length) { if (l.gap <= gaps[i] + 0.15) shared.push(...others); }
      else if (usual) own = Math.min(own, l.gap - gaps[i]);
      else other = Math.min(other, l.gap - gaps[i]);
    }
    // Limits stand equally far above and below their line. When only one of the two signs speaks for them, it is asked.
    if (own < Infinity) { if (even || own > -0.15) mark(up, down); }
    else if (other > 0.5 || even) found.push({ up, down, cost: Math.max(...gaps), shared: other > 0.5 ? shared : [up, down, ...shared] });
    else if (other > -0.15) mark(up, down);
  }
  // Of two pairs with one number in both, the one with its upper limit above, with its numbers right below each other
  // and with the smaller distance.
  const flush = (a, b) => Math.min(Math.abs(a.x0 - b.x0), Math.abs(a.x1 - b.x1), Math.abs(a.x0 + a.x1 - b.x0 - b.x1) / 2) < 0.05 * a.size;
  const order = ({ up, down, cost }) => cost + (read(up.text) < read(down.text) ? 1 : 0) + (flush(up, down) ? 0 : 1);
  found.sort((a, b) => order(a) - order(b) || b.up.y - a.up.y || a.up.x0 - b.up.x0);
  const pairs = new Map();
  const taken = new Map();
  for (const f of found) {
    if (f.shared?.length) mark(...new Set([f.up, f.down, ...f.shared]));
    const before = new Set([taken.get(f.up), taken.get(f.down)].filter(Boolean));
    if (before.size) {
      for (const pair of before) mark(...new Set([...pair, f.up, f.down]));
      continue;
    }
    taken.set(f.up, [f.up, f.down]).set(f.down, [f.up, f.down]);
    pairs.set(f.up, f.down);
  }
  return new Map([...pairs].map(([up, down]) => [up.r, down.r]));
}

// The dimension lines at which a number can stand, the nearest first: {y, from, to, gap}, in the axes of the number;
// `gap`: how far away, in sizes of its letters.
function linesAt(near, r) {
  const em = r.size;
  const [low, high] = [r.y, r.y + DIGITS * em];
  const box = boxOf([r.corner(r.x0 - em, low - 1.2 * em), r.corner(r.x1 + em, low - 1.2 * em), r.corner(r.x1 + em, high + 1.2 * em), r.corner(r.x0 - em, high + 1.2 * em)]);
  const out = [];
  for (const { line } of near.in(box)) {
    if (!line) continue;
    const l = [r.local(line[0]), r.local(line[1])].sort((p, q) => p[0] - q[0]);
    const y = l[0][1];
    if (Math.abs(y - l[1][1]) > 0.1 || l[1][0] - l[0][0] < 0.8 || out.some((o) => Math.abs(o.y - y) < 0.5 && o.from <= l[0][0] && o.to >= l[1][0])) continue;
    const [a, b] = whole(near, r, l);
    // Over or under its number, or level with it and ending beside it.
    const beside = Math.min(b[0], r.x1) - Math.max(a[0], r.x0) < 0.25 * (r.x1 - r.x0);
    if ((beside && Math.abs((low + high) / 2 - y) > 0.6 * em) || !arrowed(near, r, [a, b])) continue;
    out.push({ y, from: a[0], to: b[0], gap: Math.max(low - y, y - high, 0) / em });
  }
  return out.sort((a, b) => a.gap - b.gap || a.from - b.from);
}

// Does a dimension line go between these two numbers?
export const split = (near, up, down) => linesAt(near, up).some((l) => l.y > down.y + 0.5 * down.size && l.y < up.y + 0.1 * up.size);

// In a chain one line goes on through several dimensions. Is there an end of one, an arrow at an upright line, between
// the middles of these two numbers?
function chained(near, { y }, a, b) {
  const [from, to] = [(a.x0 + a.x1) / 2, (b.x0 + b.x1) / 2].sort((p, q) => p - q);
  return near.in(boxOf([b.corner(from, y), b.corner(to, y)])).some(({ line }) => {
    if (!line) return false;
    const [p, q] = [b.local(line[0]), b.local(line[1])];
    return Math.abs(p[0] - q[0]) < 0.3 && Math.abs(p[1] - q[1]) > 2 && p[0] > from && p[0] < to && arrowed(near, b, [[p[0], y], [p[0], y]]);
  });
}

// A level line with the pieces that go on from its ends: the part under a number is often drawn for itself.
function whole(near, r, ends) {
  return ends.map((end, i) => {
    for (let step = 0; step < 40; step += 1) {
      const [x, y] = end;
      const next = near.in(boxOf([r.corner(x, y), r.corner(x, y)]).map((v, k) => v + (k < 2 ? -0.8 : 0.8))).filter((s) => s.line)
        .map(({ line }) => [r.local(line[0]), r.local(line[1])].sort((p, q) => p[0] - q[0]))
        .find((l) => l.every((p) => Math.abs(p[1] - y) < 0.3) && Math.abs(l[1 - i][0] - x) < 0.8 && l[1][0] - l[0][0] > 0.8);
      if (!next) break;
      end = next[i];
    }
    return end;
  });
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

// Is there the bar of a fraction between these two? "clear", "crossed" or "". Nothing touches or crosses a bar, and a
// dimension line goes to its arrows and to other lines. Only an upright line through the middle of it, as a centre line,
// can also run over a fraction: then the page asks.
function barOf(near, up, down) {
  const [v0, v1] = [down.y + 0.5 * down.size, up.y + 0.1 * up.size];
  const [u0, u1] = [Math.min(up.x0, down.x0), Math.max(up.x1, down.x1)];
  let found = "";
  for (const { line } of near.in(boxOf([up.corner(u0, v0), up.corner(u1, v1)]))) {
    if (!line) continue;
    const [a, b] = [up.local(line[0]), up.local(line[1])].sort((p, q) => p[0] - q[0]);
    if (!(Math.abs(a[1] - b[1]) < 0.1 && a[1] > v0 && a[1] < v1 && a[0] < u0 + 0.3 * up.size && b[0] > u1 - 0.3 * up.size && b[0] - a[0] < 2 * (u1 - u0) + up.size)) continue;
    if (line.slice(0, 2).some(([x, y]) => near.arrows.in([x - 0.8, y - 0.8, x + 0.8, y + 0.8]).length)) continue;
    const over = near.in(boxOf([line[0], line[1]]).map((v, i) => v + (i < 2 ? -0.8 : 0.8))).filter((o) => o.line && o.line !== line).map((o) => [up.local(o.line[0]), up.local(o.line[1])]).filter(([p, q]) => crosses(p, q, a, b));
    if (!over.length) return "clear";
    const through = ([p, q]) => Math.abs(p[0] - q[0]) < 0.3 && p[0] > a[0] + 1 && p[0] < b[0] - 1 && Math.max(p[1], q[1]) > up.y + up.size && Math.min(p[1], q[1]) < down.y;
    const [from, to] = whole(near, up, [a, b]);
    if (over.every(through) && from[0] === a[0] && to[0] === b[0]) found = "crossed";
  }
  return found;
}
