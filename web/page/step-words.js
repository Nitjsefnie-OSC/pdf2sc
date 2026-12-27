// The one line that says what to do in each step (#2); that of step 1 is in scale.js (#139). Original code.

import { MOVED, words } from "./scale.js";
import { app, say } from "./work.js";

const WHAT = {
  look: "Press a size to look at it.",
  2: "Choose what you want to mark.",
  3: "Save your work.",
};

export function sayStep(n) {
  const look = n === 2 && app.work.dimensions.some((d) => !d.confirmed);
  say(look ? WHAT.look : n === 1 ? words() : WHAT[n]);
}

// A work that was saved on another drawing.
export function sayMoved() {
  if (app.reading?.moved) say(MOVED);
}
