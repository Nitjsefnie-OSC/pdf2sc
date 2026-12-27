// What is written when a person saves (#7): the work as it is, when it fits docs/format.md. If a part of it does not, which
// is a mistake of the page, the rest is saved all the same, and what is not in the file is said. Original code.

import { tidyDepths } from "./beside.js";
import { MAX_BYTES, problems, sizeOf, write } from "./check.js";
import { MOST } from "./proposals.js";

const LINES = "It is saved without the lines of the drawing, which do not fit into the file: the plugin for SolidCraft can take the sizes from it, but not build the part.";

// {text, file, left}: `left` says what is not in the file, one sentence for each. {wrong}: nothing can be saved.
export function savable(work, schemas) {
  const file = structuredClone(work);
  const { drawing } = file;
  const left = [];
  const gone = [];
  let list = file.dimensions.map((d, i) => ({ d, number: i + 1 })); // the numbers that the person sees
  const keep = (test) => {
    gone.push(...list.filter((x, i) => !test(x, i)).map(({ number }) => number));
    list = list.filter(test);
    file.dimensions = list.map(({ d }) => d);
    tidyDepths(file.dimensions);
  };
  const without = (key, text) => {
    drawing[key] = null;
    left.push(text);
  };
  if (list.length > MOST) keep((_, i) => i < MOST);
  for (let found = problems(file, schemas); found.length; found = problems(file, schemas)) {
    const bad = new Set(found.map((p) => p.match(/^dimensions\[(\d+)\]/)?.[1]).filter(Boolean).map(Number));
    if (drawing.lines && found.some((p) => p.startsWith("drawing.lines"))) without("lines", LINES);
    else if (drawing.scale && found.some((p) => p.startsWith("drawing.scale"))) without("scale", "The scale is not in the file: mark a known length again.");
    else if (drawing.general_tolerance && found.some((p) => p.startsWith("drawing.general_tolerance"))) {
      delete drawing.general_tolerance;
      left.push("The general tolerance is not in the file: choose it again in step 2.");
    } else if (bad.size) keep((_, i) => !bad.has(i));
    else return { wrong: found[0] };
  }
  if (gone.length) {
    const many = gone.length > 1;
    left.push(`Dimension${many ? "s" : ""} ${gone.slice(0, 8).join(", ")}${gone.length > 8 ? ` and ${gone.length - 8} more` : ""} (${gone.length} in all) ${many ? "are" : "is"} not in the file: it cannot hold ${many ? "them" : "it"}. Mark ${many ? "them" : "it"} again.`);
  }
  let text = write(file);
  if (drawing.lines && sizeOf(text) > MAX_BYTES) {
    without("lines", LINES);
    text = write(file);
  }
  if (sizeOf(text) > MAX_BYTES) left.push("The file is larger than 2 MB, and this page cannot open it again. Delete dimensions that you do not need, and save it once more.");
  return { text, file, left };
}
