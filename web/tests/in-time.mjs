// A limit of time that means the same on each machine (#337): the machines of the CI are of two kinds, and on the slower one the
// same reader needs half as long again, each time. A fixed piece of work, which has nothing of the page in it, says how fast the machine is.
// Original code, no packages.

import assert from "node:assert/strict";

// What the yardstick takes on a machine of the usual kind in the CI, in ms: the limits in the tests are meant for that one. The
// count of times.mjs takes about 7.5 s on such a machine, and in the CI 6.5 times as long as the yardstick (11.5 s by 1772 ms).
export const USUAL = 1150;
const MOST = 2; // no machine gets more than twice the time
const TRIES = 3; // something else can run beside one of them

// Work of the kind that the reader does: many short lines, each compared with all others, and small lists of what was found.
export function yardstick() {
  const lines = Array.from({ length: 4000 }, (_, i) => [[(i * 7919) % 800, (i * 10_473) % 590], [(i * 6101) % 800, (i * 3571) % 590]]);
  const once = () => {
    const start = performance.now();
    let near = 0;
    for (const [p, q] of lines) near += lines.filter(([r, s]) => Math.hypot(p[0] - r[0], p[1] - r[1]) < 60 || Math.hypot(q[0] - s[0], q[1] - s[1]) < 60).map(([r]) => [r[0] - p[0], r[1] - p[1]]).length;
    assert.ok(near > lines.length);
    return performance.now() - start;
  };
  return [once(), once(), once()].sort((a, b) => a - b)[1];
}

// Runs it, says how long it took, and gives what it gave. It fails when it is over the limit each time. A slower machine gets a
// longer limit; a faster one does not get a shorter one.
export function inTime(what, limit, run, { clock = () => performance.now(), yard = yardstick } = {}) {
  const all = [];
  for (let n = 0; n < TRIES; n += 1) {
    const start = clock();
    const got = run();
    const took = clock() - start;
    const measured = yard();
    const may = limit * Math.min(MOST, Math.max(1, measured / USUAL));
    all.push(`${Math.round(took)} ms of ${Math.round(may)} ms (yardstick ${Math.round(measured)} ms)`);
    console.log(`  ${what}: ${all.at(-1)}`);
    if (took < may) return got;
  }
  return assert.fail(`${what}, too slow each time: ${all.join(", ")}`);
}
