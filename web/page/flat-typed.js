// A size as a person types it into the one field for a flat outline (#31), with all that belongs to its number: 36, 36 ±0.1,
// 4x Ø9 +0.1 0. A tolerance or a count that is not typed stays as it was, and ±0 takes the tolerance away. And the thickness.
// Original code.

import { parseTolerance, parseValue, plain } from "./values.js";

// Where things are put in this list: it has one field for all of a size.
const FIELDS = {
  unit: 'under "The drawing is in"',
  times: (before) => `Type only the number behind ${before}.`,
  limits: "These are two limits. Type the upper one with its tolerance, such as 10 +0 -0.01.",
  tolerance: "Type the number and then its tolerance, such as 36 ±0.1 or 36 +0.1 -0.05.",
};
const THICK = { ...FIELDS, limits: "These are two limits. Type one number: how thick the part is.", tolerance: "Type only the number: the thickness has no tolerance here." };

// What the page would show as 0 is no size of a part.
const least = (read) => (read.value !== undefined && plain(read.value) === "0" ? { error: "This is too small for a part. Check the number." } : read);

export const typedThickness = (typed, unit) => least(parseValue(typed, "length", unit, THICK));

// {value, text, tolerance, count} or {error}. `tolerance` and `count` only when one was typed; a tolerance of 0 is none: null. `kind`, `unit`: as in values.js.
export function typedSize(typed, kind, unit) {
  const round = ["diameter", "radius"].includes(kind);
  const times = round ? typed.match(/^\s*(\d{1,3}) ?[x×] ?(?=\S)/i) : null;
  const rest = times ? typed.slice(times[0].length) : typed;
  // Where the tolerance begins; 3-7/16 and 1 1/2 have none.
  const at = rest.search(/±|\+|\s-\s?[\d.,]/);
  const [text, more] = at < 0 ? [rest.trim(), ""] : [rest.slice(0, at).trim(), rest.slice(at)];
  const { value, error } = least(parseValue(text, kind, unit, FIELDS));
  if (error) return { error };
  if (times && !(Number(times[1]) >= 1)) return { error: "Type how many holes there are, such as 4x Ø9." };
  const { tolerance, error: wrong } = parseTolerance(more, kind === "angle" ? "degree" : unit);
  if (wrong) return { error: wrong };
  const none = tolerance && !tolerance.upper && !tolerance.lower;
  return { value, text, ...(tolerance && { tolerance: none ? null : tolerance }), ...(times && { count: Number(times[1]) }) };
}
