// Reads a scan again when the person turns it by hand (#6): what was read the other way up is taken away at once, before
// anybody can confirm it, and what the person has confirmed or changed stays. Original code.

import { endsOf, propose } from "./proposals.js";
import { orScan, quarterOf } from "./scan-page.js";
import { app, say } from "./work.js";

const WAIT = 900; // ms after the last press: half a turn is two presses

// Takes the proposals of this reading away that nobody has touched, and the scale that came from it.
function takeBack(work, reading) {
  // The unit of all lengths can have been chosen since then, and saving gives each one a key: no change of this one.
  const plain = (d) => JSON.stringify({ ...d, unit: null, key: undefined });
  const untouched = (d) => reading.made.has(d.id) && plain(JSON.parse(reading.made.get(d.id))) === plain(d);
  work.dimensions = work.dimensions.filter((d) => !untouched(d));
  if (reading.scale && endsOf(work.drawing) === reading.scale) work.drawing.scale = null;
  // Nothing of it is in sight until the new reading is there.
  reading.quarter = null;
  reading.result = { ...reading.result, sizes: [], others: [], tell: [], scale: { state: "none" }, none: "again" };
}

// `on`: {begin(): a new job, going(job), attach(file, number), end(job)} of app.js. Returns what a turn calls.
export function startAgain(on) {
  let later = null;
  const read = async () => {
    const { file, work, reading } = app;
    if (!file || !reading || reading.quarter === quarterOf(work.drawing.turn)) return;
    const mine = on.begin();
    const going = () => on.going(mine) && app.work === work;
    try {
      const page = await on.attach(file, work.drawing.page.number);
      page.bitmap.close();
      const result = await orScan({ state: "scan", sizes: [], others: [], tell: [] }, page, work.drawing.turn, going);
      if (!going()) return;
      propose(work, result, true, undefined, reading);
      app.reading.quarter = quarterOf(work.drawing.turn);
      const stay = work.dimensions.filter((d) => !app.reading.made.has(d.id)).length;
      say(`The page has read the drawing again, as you turned it.${stay ? ` ${stay} that you confirmed or marked before stayed: look at them again.` : ""}`);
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
    say("Turned. The page reads the drawing again in a moment.");
    later = setTimeout(read, WAIT);
  };
}
