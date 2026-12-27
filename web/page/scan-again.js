// Reads a scan again when the person turns it by hand (#6): the proposals that were read the other way up are taken away at
// once, before anybody can confirm them. All else stays as it is (scan-kept.js). Original code.

import { propose } from "./proposals.js";
import { changes } from "./scan-kept.js";
import { fromScan, orScan, quarterOf } from "./scan-page.js";
import { $, app, isTyped, say } from "./work.js";

const WAIT = 900; // ms after the last press: half a turn is two presses

// Takes the proposals away that nobody has confirmed, also those from a saved work: each press that keeps a change of a
// size confirms it too, so nobody has touched these.
export function takeBack(work, reading) {
  work.dimensions = work.dimensions.filter((d) => d.confirmed || d.corrected_from || !fromScan(d));
  // Nothing of it is in sight until the new reading is there.
  reading.quarter = null;
  reading.result = { ...reading.result, sizes: [], others: [], tell: [], scale: { state: "none" }, none: "again" };
}

// Something that the new reading would close: a form, a question, points that are being set, or a drawing that opens.
const inUse = () => isTyped() || !$("dimension").hidden || !$("scale-form").hidden || app.stage.tool || $("ask").open || $("view").inert;

// `on`: {begin(): a new job, going(job), attach(file, number), end(job)} of app.js. Returns what a turn calls.
export function startAgain(on) {
  let later = null;
  const read = async (turned, told) => {
    const { file, work, reading } = app;
    if (work !== turned || !file || !reading || reading.quarter === quarterOf(work.drawing.turn)) return;
    if (inUse()) {
      if (!told && !$("view").inert) say("The page reads the drawing again when you have finished here.");
      later = setTimeout(read, WAIT, turned, told || !$("view").inert);
      return;
    }
    const mine = on.begin();
    const going = () => on.going(mine) && app.work === work;
    try {
      const page = await on.attach(file, work.drawing.page.number);
      page.bitmap.close();
      const stay = work.dimensions.length;
      const result = await orScan({ state: "scan", sizes: [], others: [], tell: [] }, page, work.drawing.turn, going);
      if (!going()) return;
      propose(work, result, true, undefined, reading);
      app.reading.quarter = quarterOf(work.drawing.turn);
      say(["The page has read the drawing again, as you turned it.", stay && `${stay} that you confirmed or marked before stayed: look at them again.`, ...changes(work)].filter(Boolean).join(" "));
    } catch (e) {
      if (going()) say(e.message, true);
    } finally {
      on.end(mine);
    }
  };
  return () => {
    const { reading, work } = app;
    clearTimeout(later);
    if (!reading?.result.scan || reading.result.none === "stopped" || reading.quarter === quarterOf(work.drawing.turn)) return;
    takeBack(work, reading);
    say("Turned. What you had not confirmed is taken away, and the page reads the drawing again in a moment.");
    later = setTimeout(read, WAIT, work, false);
  };
}
