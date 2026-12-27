// Finds arrow heads on the lines of a scan (#5): along each line it is measured how far the ink reaches to both sides;
// where that grows evenly and then ends at once, there is an arrow, filled or open. Slashes are short lines over the end
// of a longer one. Common practice of measuring a profile. Original code.

import { distance } from "./geometry.js";

// The thickness of the ink across the line at each step along it, from `-over` to its length and `over` more.
function profile({ w, h, b }, line, over, most) {
  const long = distance(line.a, line.b);
  const way = [(line.b[0] - line.a[0]) / long, (line.b[1] - line.a[1]) / long];
  const n = Math.round(long + 2 * over);
  const out = new Float32Array(n + 1);
  const wide = new Float32Array(n + 1); // from the outermost ink on one side to that on the other, when both are as far
  const ink = (x, y) => x >= 0 && y >= 0 && x < w && y < h && b[Math.round(y) * w + Math.round(x)] === 1;
  for (let i = 0; i <= n; i += 1) {
    const [x, y] = [line.a[0] + way[0] * (i - over), line.a[1] + way[1] * (i - over)];
    const at = (s) => ink(x - way[1] * s, y + way[0] * s);
    // The middle can lie beside the ink by a pixel.
    const from = [0, 0.7, -0.7].find(at);
    if (from === undefined) continue;
    let [up, down] = [from, from];
    while (up < most && at(up + 0.5)) up += 0.5;
    while (down > -most && at(down - 0.5)) down -= 0.5;
    out[i] = up - down + 1;
    // One side alone is a line that starts here, not an arrow.
    if (Math.min(up, -down) < 0.18 * (up - down)) out[i] = -out[i];
    let [left, right] = [0, 0];
    for (let s = 0; s <= 0.4 * most; s += 0.5) {
      if (at(s)) left = s;
      if (at(-s)) right = s;
    }
    wide[i] = Math.abs(left - right) <= 1.6 + 0.12 * (left + right) ? left + right + 1 : 0;
  }
  return { out, wide, way, long };
}

// A straight line through the values from i to j: {slope, fit, zero: where it is nothing}, or null.
function ramp(list, i, j) {
  const n = j - i + 1;
  let [sx, sy, sxx, sxy, syy] = [0, 0, 0, 0, 0];
  for (let k = i; k <= j; k += 1) {
    const v = Math.abs(list[k]);
    [sx, sy, sxx, sxy, syy] = [sx + k, sy + v, sxx + k * k, sxy + k * v, syy + v * v];
  }
  const [xx, xy, yy] = [sxx - (sx * sx) / n, sxy - (sx * sy) / n, syy - (sy * sy) / n];
  if (!xx || !yy || !xy) return null;
  return { slope: xy / xx, fit: (xy * xy) / (xx * yy), zero: sx / n - (sy / n / xy) * xx };
}

const median = (list) => (list.length ? [...list].sort((a, b) => a - b)[list.length >> 1] : 0);

// The part of a heap of thicknesses that only grows, or only falls: without the edge of a line that crosses there, and
// without the rounded back of the arrow. `back`: so many times longer than its back an arrow is at least.
function growing(list, [i, j], tall, back) {
  const at = (k) => Math.abs(list[k] ?? 0);
  if (at(i - 1) >= tall) while (i < j && at(i) > at(i + 1)) i += 1;
  if (at(j + 1) >= tall) while (j > i && at(j) > at(j - 1)) j -= 1;
  let top = i;
  for (let k = i; k <= j; k += 1) if (at(k) > at(top)) top = k;
  const [left, right] = [top - i, j - top];
  if (left > back * right) return [i, top];
  return right > back * left ? [top, j] : [i, j];
}

// The arrows of one line: [{tip, way, long, wide}]; `way` points out of the arrow over its tip.
function onLine(ink, line, cap) {
  const over = Math.round(0.3 * cap);
  const { out, wide, way, long } = profile(ink, line, over, 1.65 * cap);
  const plain = median([...out].filter((v) => v > 0 && v < 0.5 * cap)) || 1;
  const tall = 1.6 * cap;
  const crossings = [];
  const heaps = [];
  let [run, high] = [null, null];
  for (let i = 0; i <= out.length; i += 1) {
    const v = Math.abs(out[i] ?? 0);
    if (v >= tall) high ??= i;
    else if (high !== null) {
      crossings.push((high + i - 1) / 2);
      high = null;
    }
    const thick = v > plain + Math.max(1.5, 0.06 * cap) && v < tall && (out[i] > 0 || v < plain + 0.25 * cap);
    if (thick) run ??= i;
    else if (run !== null) {
      heaps.push([run, i - 1]);
      run = null;
    }
  }
  const found = [];
  // A small print makes the rounded back nearly half as long as the arrow (#83): that is tried when nothing else is found.
  for (const heap of heaps) if (!grows(heap, 2.5)) grows(heap, 1.9);
  function grows(heap, back) {
    const before = found.length;
    const [i, j] = growing(out, heap, tall, back);
    const n = j - i + 1;
    if (n < 0.22 * cap || n > 3.2 * cap) return false;
    let most = 0;
    for (let k = i; k <= j; k += 1) most = Math.max(most, Math.abs(out[k]));
    if (most < Math.max(plain + 2, 0.16 * cap) || most > 1.5 * cap) return false;
    // A straight line through the thicknesses: it must rise or fall, and lie near to them.
    const r = ramp(out, i, j);
    if (r && r.fit > 0.6 && Math.abs(r.slope) > 0.1 && Math.abs(r.slope) < 1.6) keep(r, r.slope > 0 ? j : i, most, r.slope > 0 ? i : j);
    return found.length > before;
  }
  if (!found.length) open();
  // `r.zero`, where the thickness would be nothing, is the tip.
  function keep({ slope, fit, zero: point }, back, most, front = back) { // without `front`: an open arrow
    // An arrow drawn by hand has a blunt tip: it ends where its ink does, or at the line that it touches.
    const touched = crossings.find((c) => front !== back && Math.abs(c - front) < 0.5 * cap && (c - front) * (point - front) > 0);
    const blunt = front !== back && Math.abs(point - front) > 0.3 * cap && Math.abs(out[front]) > plain + 0.16 * cap;
    const zero = touched ?? (blunt ? front + Math.sign(point - front) * 0.1 * cap : point);
    const size = Math.abs(back - zero);
    if (size < 0.35 * cap || size > 3.4 * cap || (most > 1.02 * cap && size < 0.75 * most)) return;
    // The tip stands at the middle of the line that it touches.
    const stop = crossings.filter((c) => Math.abs(c - zero) < 0.36 * cap).sort((a, b) => Math.abs(a - zero) - Math.abs(b - zero))[0];
    const s = (stop ?? zero) - over;
    found.push({ s, tip: [line.a[0] + way[0] * s, line.a[1] + way[1] * s], way: slope > 0 ? [-way[0], -way[1]] : [...way], long: size, wide: most, stop: stop !== undefined, fit, open: front === back });
  }
  // Open arrows: from a place on the line two strokes go apart evenly, and end together.
  function open() {
    for (let i = 0; i < wide.length; i += 1) {
      if (!(wide[i] > plain + 1.5)) continue;
      let j = i;
      while (j + 1 < wide.length && wide[j + 1] > plain + 1.5) j += 1;
      if (j - i + 1 > 0.3 * cap && j - i + 1 < 2 * cap) {
        const r = ramp(wide, i, j);
        const most = Math.max(...wide.slice(i, j + 1));
        if (r && r.fit > 0.93 && most > 0.24 * cap && Math.abs(r.slope) > 0.15 && Math.abs(r.slope) < 1.3) keep(r, r.slope > 0 ? j : i, most);
      }
      i = j;
    }
  }
  // Of two at one tip the better one stays.
  return { line, long, arrows: found.filter((a) => !found.some((o) => o !== a && Math.abs(o.s - a.s) < 0.2 * cap && Math.sign(o.way[0] * way[0] + o.way[1] * way[1]) === Math.sign(a.way[0] * way[0] + a.way[1] * way[1]) && (o.fit > a.fit || (o.fit === a.fit && o.s < a.s)))) };
}

// The arrows of all lines. A tip near to a circle is put on it; a line that ends short of its tip is drawn up to it.
export function arrowsOn(ink, lines, rounds, cap) {
  const out = [];
  for (const line of lines) {
    if (distance(line.a, line.b) < 0.6 * cap) continue;
    const { arrows } = onLine(ink, line, cap);
    for (const a of arrows) {
      const c = !a.stop && rounds.map((r) => ({ r, off: distance(a.tip, r.centre) - r.radius })).filter(({ off }) => Math.abs(off) < 0.4 * cap).sort((p, q) => Math.abs(p.off) - Math.abs(q.off))[0];
      if (c) {
        const out2 = [a.tip[0] - c.r.centre[0], a.tip[1] - c.r.centre[1]];
        const l = Math.hypot(...out2) || 1;
        const along = (out2[0] * a.way[0] + out2[1] * a.way[1]) / l;
        if (Math.abs(along) > 0.6) a.tip = a.tip.map((v, i) => v - (a.way[i] * c.off) / along);
      }
      if (out.some((o) => distance(o.tip, a.tip) < 0.25 * cap && o.way[0] * a.way[0] + o.way[1] * a.way[1] > 0.9)) continue;
      out.push(a);
      for (const end of ["a", "b"]) if (distance(line[end], a.tip) < 0.7 * cap && distance(a.tip, line[end === "a" ? "b" : "a"]) > distance(line.a, line.b) - 0.7 * cap) line[end] = [...a.tip];
    }
  }
  return out;
}

// The arrows at the ends of arcs: the round lines of angles. Near its end an arc is as good as straight.
export function arrowsOnArcs(ink, rounds, cap) {
  const out = [];
  for (const c of rounds) {
    if (c.sweep > 6.2 || c.radius < 1.2 * cap || c.sweep * c.radius < 1.6 * cap) continue;
    const on = (a) => [c.centre[0] + c.radius * Math.cos(a), c.centre[1] + c.radius * Math.sin(a)];
    const back = Math.min(c.sweep / 2, (1.5 * cap) / c.radius);
    for (const [end, sign] of [[c.from, 1], [c.from + c.sweep, -1]]) {
      const line = { a: on(end), b: on(end + sign * back) };
      const long = distance(line.a, line.b);
      const best = onLine(ink, line, cap).arrows.filter(({ s, way }) => s < 0.6 * cap && (way[0] * (line.a[0] - line.b[0]) + way[1] * (line.a[1] - line.b[1])) / long > 0.9).sort((p, q) => q.fit - p.fit)[0];
      if (!best) continue;
      const a = Math.atan2(best.tip[1] - c.centre[1], best.tip[0] - c.centre[0]);
      out.push({ ...best, tip: on(a), arc: c, end: sign });
    }
  }
  // The arc goes exactly to its tips.
  for (const { arc, tip, end } of out) {
    const a = Math.atan2(tip[1] - arc.centre[1], tip[0] - arc.centre[0]);
    const near = (v) => a + 2 * Math.PI * Math.round((v - a) / (2 * Math.PI));
    const last = arc.from + arc.sweep;
    if (end > 0) [arc.sweep, arc.from] = [last - near(arc.from), near(arc.from)];
    else arc.sweep = near(last) - arc.from;
  }
  return out;
}

// Short slanted lines over the end of a longer line, or over a place where it goes on to the next size. The longer line is
// made to end exactly there, and the slash to lie evenly on both sides of it. Returns all lines, some of them cut in two.
export function slashed(lines, cap) {
  const all = lines.map(({ a, b }) => ({ a, b, long: distance(a, b), way: [b[0] - a[0], b[1] - a[1]].map((v) => v / (distance(a, b) || 1)) }));
  const out = new Set(all);
  for (const s of all) {
    if (s.long < 0.4 * cap || s.long > 1.9 * cap) continue;
    const middle = [(s.a[0] + s.b[0]) / 2, (s.a[1] + s.b[1]) / 2];
    for (const l of [...out]) {
      if (l === s || l.long < 1.3 * s.long || Math.abs(Math.abs(l.way[0] * s.way[0] + l.way[1] * s.way[1]) - Math.SQRT1_2) > 0.1) continue;
      const d = [middle[0] - l.a[0], middle[1] - l.a[1]];
      const [on, off] = [d[0] * l.way[0] + d[1] * l.way[1], Math.abs(d[0] * l.way[1] - d[1] * l.way[0])];
      if (off > 0.14 * cap || on < -0.2 * cap || on > l.long + 0.2 * cap) continue;
      const at = [l.a[0] + l.way[0] * on, l.a[1] + l.way[1] * on];
      for (const end of ["a", "b"]) s[end] = s[end].map((v, i) => v + at[i] - middle[i]);
      if (on < 0.8 * cap) l.a = at;
      else if (on > l.long - 0.8 * cap) l.b = at;
      else {
        out.delete(l);
        for (const [a, b] of [[l.a, at], [at, l.b]]) out.add({ a, b, long: distance(a, b), way: l.way });
        continue;
      }
      l.long = distance(l.a, l.b);
    }
  }
  return [...out].map(({ a, b }) => ({ a: [...a], b: [...b] }));
}

// The arrow as a filled shape with three corners, as a CAD program would draw it.
export function cornersOf({ tip, way, long, wide }) {
  const half = Math.min(wide, long / 1.6) / 2;
  const back = [tip[0] - way[0] * long, tip[1] - way[1] * long];
  return [tip, [back[0] - way[1] * half, back[1] + way[0] * half], [back[0] + way[1] * half, back[1] - way[0] * half]];
}
