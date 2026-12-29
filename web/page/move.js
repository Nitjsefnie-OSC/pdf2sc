// "Move the mark" in the form of step 2 (#58): the grips come only when the person asks for them, for a chosen mark shows what
// it marks. Original code.

import { partners } from "./judge.js";
import { $, app, goToView, say } from "./work.js";

export function showMove(there) {
  $("move").hidden = !there;
  $("move").textContent = app.stage.moving ? "Done moving" : "Move the mark";
}

export const BY_KEYS = " The arrows move the large one, Enter takes the next, Escape ends.";

// `byKeys`: the button was pressed with a key, so the keys are told too.
export function moveMark(on, byKeys = false) {
  app.stage.set({ moving: on, grip: on ? 0 : null });
  showMove(true);
  if (!on) {
    say(`Press "${$("add").textContent}" to keep the mark as it is now.`);
    return $("move").focus({ preventScroll: true });
  }
  app.stage.closeUp();
  goToView();
  const round = ["diameter", "radius"].includes(app.stage.kind);
  const keys = byKeys && $("view").matches(":focus-visible") ? BY_KEYS : "";
  return say(`${round ? "Drag a square: one moves the circle, the other changes its size." : "Drag a square to move the mark."}${keys}`);
}

// What the drawing shows of a chosen dimension, in words.
export function placed(d) {
  const n = partners(d, app.reading).length;
  return `Dimension ${app.work.dimensions.indexOf(d) + 1} is marked on the drawing${n ? `: ${n + 1} circles of this size` : ""}.`;
}
