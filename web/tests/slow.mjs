// The limits of time (in-time.mjs, #337) on made-up machines: a slow machine does not fail, a slow reader does, on each machine.
// Usage: node web/tests/slow.mjs. Original code, no packages.

import assert from "node:assert/strict";
import { USUAL, inTime } from "./in-time.mjs";

const say = console.log;
// Does a reader that needs these times, one for each try, keep a limit of 12 s where the yardstick takes `yard` times the usual?
function keeps(yard, ...times) {
  let [now, tries] = [0, 0];
  const run = () => { now += times[Math.min(tries, times.length - 1)]; tries += 1; return "read"; };
  console.log = () => {};
  try {
    assert.equal(inTime("made up", 12_000, run, { clock: () => now, yard: () => yard * USUAL }), "read");
    return tries;
  } catch (e) {
    assert.match(e.message, /too slow each time/);
    return false;
  } finally {
    console.log = say;
  }
}

// The times of the CI: about 7.5 s on a usual machine, up to 13.7 s on a slow one, on which each try is as slow.
assert.equal(keeps(1, 7500), 1, "a usual machine");
assert.equal(keeps(1.65, 12_500), 1, "a slow machine");
assert.equal(keeps(1.8, 13_700), 1, "the slowest one so far");
assert.equal(keeps(1, 12_500, 7500), 2, "something else ran beside the first try");
// A reader that needs twice as long.
assert.equal(keeps(1, 15_000), false, "a slow reader on a usual machine");
assert.equal(keeps(1.65, 25_000), false, "a slow reader on a slow machine");
assert.equal(keeps(0.5, 12_500), false, "a fast machine gets no longer limit");
assert.equal(keeps(9, 24_500), false, "no machine gets more than twice the time");
console.log("The limits of time: a slow machine keeps them, a slow reader does not.");
