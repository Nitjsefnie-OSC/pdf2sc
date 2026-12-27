// The one line that says what to do in each step (#2). Original code.

import { app, say } from "./work.js";

const WHAT = {
  1: "Turn the drawing upright, then set the scale.",
  look: "Press a size to look at it.",
  read: "The page has read this drawing. Look at the unit and the scale, then at each size.",
  moved: "Your saved work is on another drawing now, and none of its sizes is confirmed for it. Look first at what has changed, and at the unit and the scale.",
  picture: "The page cannot read the numbers in a picture: you mark each size and type its number, and the page measures whether it fits the drawing.",
  2: "Choose what you want to mark.",
  3: "Save your work.",
};

export function sayStep(n) {
  const { dimensions } = app.work;
  const proposals = dimensions.some((d) => d.read_by.who === "reader" && !d.confirmed);
  const look = n === 2 && dimensions.some((d) => !d.confirmed);
  say(look ? WHAT.look : proposals && n === 1 ? (app.reading?.moved ? WHAT.moved : WHAT.read) : n === 1 && app.work.drawing.kind !== "pdf" ? WHAT.picture : WHAT[n]);
}

// A work that was saved on another drawing.
export function sayMoved() {
  if (app.reading?.moved) say(WHAT.moved);
}
