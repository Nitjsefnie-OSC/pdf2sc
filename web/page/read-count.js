// Which circles of the drawing a count such as 4 HOLES means, and whether there are as many (#58): the whole circles that are
// as large as the one at the callout. Another number than the drawing says is a doubt. Original code.

import { circle, distance } from "./geometry.js";

const LIKE = 0.12; // points: a CAD program draws equal holes equally large; a scan does not (scan.js)
const WHOLE = 6.2; // of the 6.28 of a full circle

// Gives each diameter at a circle `alike`: the middles of the other circles that belong to it. `near`: how far the radii of
// equal holes can be apart.
export function countCircles(sizes, circles, near = LIKE) {
  const like = (a, b) => a.dash === b.dash && Math.abs(a.radius - b.radius) < near;
  const whole = circles.filter((c) => c.sweep > WHOLE);
  const groups = [];
  for (const s of sizes) {
    const at = s.kind === "diameter" && s.points.length === 3 && circle(...s.points);
    const own = at && whole.find((c) => Math.abs(c.radius - at.radius) < near && distance(c.centre, at.centre) < 0.5);
    if (!own) continue; // such as a shaft from its side
    const group = groups.find((g) => like(g[0].own, own));
    if (group) group.push({ s, own });
    else groups.push([{ s, own }]);
  }
  for (const group of groups) {
    const all = whole.filter((c) => like(c, group[0].own));
    // Two texts at one circle speak of the same holes.
    const said = new Map();
    for (const { s, own } of group) said.set(own, Math.max(s.count, said.get(own) ?? 0));
    const sum = [...said.values()].reduce((a, b) => a + b, 0);
    for (const { s, own } of group) {
      const mine = all.filter((c) => c !== own && !said.has(c));
      // With several callouts of one size it is only known which circles belong to which when the numbers say so.
      s.alike = said.size === 1 || mine.length === s.count - 1 ? mine.map((c) => c.centre.map((n) => Math.round(n * 100) / 100)) : [];
      if (sum === all.length) continue;
      s.look = true;
      const found = `the page finds ${all.length} circle${all.length === 1 ? "" : "s"} of this size`;
      if (said.size > 1) s.hints.push(`The callouts of this size name ${sum} together, but ${found}.`);
      else if (sum > 1) s.hints.push(`The drawing says ${sum}, but ${found}.`);
      else s.hints.push(`${found[0].toUpperCase()}${found.slice(1)}, but the drawing says no count. How many belong to it?`);
    }
  }
}
