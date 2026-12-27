// Numbers that are part of a sign and no size (#141): the number of a note in a hexagon, the roughness at the sign of a
// surface, and a scale that is written as a fraction behind the word SCALE. The forms were measured on ten sheets of
// DOD-STD-00100D; all lengths here are in heights of the letters. Original code.

import { distance } from "./geometry.js";
import { boxOf } from "./read-near.js";
import { middle } from "./read-texts.js";

const linesIn = (near, box) => near.in(box).filter((s) => s.line).map((s) => s.line);
const around = ([x, y], far) => [x - far, y - far, x + far, y + far];

// Does the number stand alone in a small hexagon? Six lines of one length go around it from end to end, with their corners
// equally far from its middle.
export function inHexagon(near, r) {
  const at = middle(r);
  const sides = linesIn(near, around(at, 2 * r.size)).filter(([a, b]) => distance(a, b) > 0.5 * r.size && distance(a, b) < 2 * r.size && distance(a, at) < 2.2 * r.size && distance(b, at) < 2.2 * r.size);
  if (sides.length > 60) return false;
  const touch = (p, q) => distance(p, q) < 0.08 * r.size;
  return sides.some((first) => {
    const [corners, used] = [[first[0]], new Set([first])];
    let end = first[1];
    while (corners.length < 6) {
      const next = sides.find((l) => !used.has(l) && (touch(l[0], end) || touch(l[1], end)));
      if (!next) return false;
      corners.push(end);
      used.add(next);
      end = touch(next[0], end) ? next[1] : next[0];
    }
    if (!touch(end, first[0])) return false;
    const centre = [0, 1].map((i) => corners.reduce((n, p) => n + p[i], 0) / 6);
    const reach = corners.map((p) => distance(p, centre));
    const long = [...used].map(([a, b]) => distance(a, b));
    return distance(centre, at) < 0.4 * r.size && [reach, long].every((list) => Math.max(...list) < 1.2 * Math.min(...list));
  });
}

// Does the number stand over the short leg of a surface sign? Two slanted lines meet in a point below it, the right one is
// clearly longer and goes up beside the number. The legs of an open arrow or of a groove are equally long.
export function atSurface(near, r) {
  const em = r.size;
  const box = boxOf([r.corner(r.x0 - 0.5 * em, r.y - 1.4 * em), r.corner(r.x1 + 2 * em, r.y + 1.2 * em)]);
  const legs = linesIn(near, box).map((line) => [r.local(line[0]), r.local(line[1])].sort((a, b) => a[1] - b[1])).filter(([a, b]) => {
    const slope = Math.abs(b[1] - a[1]) / Math.max(1e-9, Math.abs(b[0] - a[0]));
    return slope > 0.85 && slope < 2.6 && b[1] - a[1] > 0.3 * em && b[1] - a[1] < 3 * em
      && a[1] > r.y - 1.3 * em && a[1] < r.y - 0.3 * em && a[0] > r.x0 && a[0] < r.x1 + 0.8 * em;
  });
  const high = ([a, b]) => b[1] - a[1];
  return legs.some((left) => left[1][0] < left[0][0] && left[1][1] < r.y + 0.2 * em
    && legs.some((right) => right[1][0] > right[0][0] && distance(left[0], right[0]) < 0.1 * em && high(right) > 1.6 * high(left) && right[1][1] > r.y + 0.2 * em));
}

// The two numbers of a scale that stand above each other, with a bar between them, right behind the word SCALE.
export function stackedScale(near, runs) {
  const whole = runs.filter((r) => /^\d{1,3}$/.test(r.text));
  return runs.filter((r) => /\bSCALE ?[:=]?$/i.test(r.text)).flatMap((word) => {
    const beside = whole.filter((r) => r.along[0] * word.along[0] + r.along[1] * word.along[1] > 0.999 && r.x0 > word.x1 - 0.3 * word.size && r.x0 < word.x1 + 3 * word.size);
    for (const up of beside) for (const down of beside) {
      const em = Math.max(up.size, down.size);
      const [low, high] = [down.y + 0.5 * down.size, up.y + 0.1 * up.size];
      if (up.y <= word.y || down.y >= word.y + 0.2 * em || up.y - down.y > 2.2 * em || Math.min(up.x1, down.x1) <= Math.max(up.x0, down.x0)) continue;
      const bar = linesIn(near, boxOf([up.corner(up.x0, low), up.corner(up.x1, high)])).some((line) => {
        const [a, b] = [up.local(line[0]), up.local(line[1])].sort((p, q) => p[0] - q[0]);
        return Math.abs(a[1] - b[1]) < 0.1 && a[1] > low && a[1] < high && a[0] < Math.min(up.x0, down.x0) + 0.3 * em && b[0] > Math.max(up.x1, down.x1) - 0.3 * em && b[0] - a[0] < 4 * em;
      });
      if (bar) return [up, down];
    }
    return [];
  });
}
