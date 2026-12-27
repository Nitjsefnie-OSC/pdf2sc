// The letters in a circle behind a tolerance or a datum (#111): the M of "at maximum material" is no datum M. The form of a
// frame: ASME Y14.5 and ISO 1101. Original code.

import { distance } from "./geometry.js";
import { frame, ringOf } from "./read-box.js";
import { circled } from "./symbols.js";

const MOST = 400; // strokes at one letter

// Letters in a drawn circle that stand in a tolerance frame become one sign: 0.1 Ⓜ. The circle is then no sign of its own.
export function circles(runs, near) {
  for (const r of runs) {
    const [, before, letter] = r.text.match(/^(.*?)([EFLMPSTU])$/) ?? [];
    if (!letter || !(before === "" || /[\d ]$/.test(before))) continue;
    const em = r.size;
    const spot = r.corner(r.x1 - 0.4 * em, r.y + 0.35 * em);
    const far = 1.2 * em;
    const strokes = [];
    let ring = null;
    for (const { line, arc } of near.in([spot[0] - far, spot[1] - far, spot[0] + far, spot[1] + far])) {
      if (arc && arc.sweep > 5.5 && arc.radius > 0.4 * em && arc.radius < 1.1 * em && distance(arc.centre, spot) < 0.35 * em) ring = [arc];
      else if (line) strokes.push(Object.assign([line[0], line[1]], { of: [line] }));
      else if (arc.radius < 1.1 * em) {
        const points = Array.from({ length: 9 }, (_, i) => arc.from + (arc.sweep * i) / 8).map((t) => [arc.centre[0] + arc.radius * Math.cos(t), arc.centre[1] + arc.radius * Math.sin(t)]);
        for (let i = 1; i < points.length; i += 1) strokes.push(Object.assign([points[i - 1], points[i]], { of: [arc] }));
      }
    }
    if (!ring && strokes.length < MOST) {
      const found = ringOf(strokes, 1.6 * em);
      if (found && found.r > 0.4 * em && distance(found.c, spot) < 0.35 * em) ring = [...found.own].flatMap((s) => s.of);
    }
    if (!ring || !((frame(near, r)?.cells ?? 0) > 1)) continue;
    for (const o of ring) near.aside.add(o);
    r.text = `${before}${circled(letter)}`;
  }
}
