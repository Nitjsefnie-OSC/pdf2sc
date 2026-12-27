// A size as a person types it into the one field for a flat outline (#31), with all that belongs to its number: 36, 36 ±0.1,
// 4x Ø9 +0.1 0. What is typed is all of it: without a tolerance the size has none. Original code.

import { parseTolerance, parseValue } from "./values.js";

// {value, text, tolerance, count} or {error}. `count` only when one was typed. `kind`, `unit`: as in values.js.
export function typedSize(typed, kind, unit) {
  const round = ["diameter", "radius"].includes(kind);
  const times = round ? typed.match(/^\s*(\d{1,3}) ?[x×] ?(?=\S)/i) : null;
  const rest = times ? typed.slice(times[0].length) : typed;
  // Where the tolerance begins; 3-7/16 and 1 1/2 have none.
  const at = rest.search(/±|\+|\s-\s?[\d.,]/);
  const [text, more] = at < 0 ? [rest.trim(), ""] : [rest.slice(0, at).trim(), rest.slice(at)];
  const { value, error } = parseValue(text, kind, unit);
  if (error) return { error };
  if (times && !(Number(times[1]) >= 1)) return { error: "Type how many holes there are, such as 4x Ø9." };
  const { tolerance, error: wrong } = parseTolerance(more, kind === "angle" ? "degree" : unit);
  if (wrong) return { error: wrong };
  return { value, text, tolerance, ...(times && { count: Number(times[1]) }) };
}
