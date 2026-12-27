// Reads a scan again when the person turns it by hand (#6): the proposals that were read the other way up are taken away at
// once, before anybody can confirm them. All else stays as it is (scan-kept.js). Original code.

import { tidyDepths } from "./beside.js";
import * as engine from "./engine.js";
import { fromScan } from "./judge.js";
import { propose } from "./proposals.js";
import { changes } from "./scan-kept.js";
import { orScan, quarterOf } from "./scan-page.js";
import { $, app, forms, say } from "./work.js";

const WAIT = 900; // ms after the last press: half a turn is two presses

// Takes the proposals away that nobody has confirmed, also those from a saved work: each press that keeps a change of a
// size confirms it too, so nobody has touched these. The list of a work that was made on another drawing stays: it was
// confirmed there (other-drawing.js). So does the hole of a confirmed depth: without it the depth would be another one.
export function takeBack(work, reading) {
  const stays = (d) => d.confirmed || d.corrected_from || reading.brought.has(d.id) || !fromScan(d);
  const holes = new Set(work.dimensions.filter(stays).map((d) => d.belongs_to));
  work.dimensions = work.dimensions.filter((d) => stays(d) || holes.has(d.id));
  tidyDepths(work.dimensions);
  // Nothing of it is in sight until the new reading is there.
  reading.quarter = null;
  reading.result = { ...reading.result, sizes: [], others: [], tell: [], scale: { state: "none" }, none: "again" };
  app.result = { ...app.result, title: null, general: null, none: "again" };
}

// Something that the new reading would close: a form, a question, points that are being set, or a drawing that opens. What
// is typed for the general tolerance stays in its field (general.js).
const inUse = () => forms.some((typed) => typed()) || !$("dimension").hidden || !$("scale-form").hidden || app.stage.tool || $("ask").open || $("view").inert;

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
      // The real texts of the file (#111) are in no picture: they are taken from it again, as when it was opened.
      const own = await engine.readPage().catch(() => ({ state: "scan", sizes: [], others: [], tell: [] }));
      if (!going()) return;
      const result = await orScan(own, page, work.drawing.turn, going);
      if (!going()) return;
      propose(work, result, true, null, undefined, reading);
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
