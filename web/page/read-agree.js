// A note and a title block that both give a general tolerance (#96): TOLERANCES ±.003 on the sheet, and TWO PLACE ±.020, THREE
// PLACE ±.003 in the block. They are compared for each kind of size by itself, as a person does: by the digits behind its
// point. When they say the same for all sizes of the sheet that need one, nothing is open. For a kind that they do not agree
// about no value is given, and the page says so at a size that comes later. Original code.

// The number of decimals as the drawing shows them: 3 for .500, 0 for 40, "fraction" for 3 7/16; null when that is not clear.
export function placesOf(text) {
  if (/[/\u2044]/.test(text)) return "fraction";
  const [number, second] = text.match(/\d+[.,]\d+|[.,]\d+|\d+/g) ?? [];
  if (!number || second || (/^[1-9]\d{0,2},\d{3}$/.test(number))) return null;
  return number.split(/[.,]/)[1]?.length ?? 0;
}

const KINDS = [0, 1, 2, 3, 4, 5, "fraction", "angle"];

// Do these words speak of a size of this kind? One for all does of each length, .XX of those with two decimals.
export const speaksOf = (rule, kind) => (kind === "angle" || rule.for === "angle" ? rule.for === kind
  : rule.for === "all" || (kind === "fraction" ? rule.for === "fraction" : rule.for === "decimals" && (rule.places === kind || (rule.places === null && kind > 0))));

// The kinds of the sizes that a general tolerance is for; null when one of them is not clear. One with a tolerance of its own,
// a basic size and one for reference need none. A depth is written as a note.
function kindsOf(sizes) {
  const need = sizes.filter((s) => (s.kind === "note" ? s.about === "depth" : !s.tolerance && !s.reference && !s.basic));
  const kinds = need.map((s) => (s.kind === "angle" ? "angle" : s.text && placesOf(s.text)));
  return kinds.length && kinds.every((k) => KINDS.includes(k)) ? new Set(kinds) : null;
}

// `rules`: all that the sheet says; `sizes`: those that were read. The rules for each kind that they agree about; null when they
// do not agree about a size of this sheet, or say nothing about any.
export function agreed(rules, sizes) {
  const used = kindsOf(sizes);
  if (!used) return null;
  const out = [];
  for (const kind of KINDS) {
    const [one, ...more] = rules.filter((r) => speaksOf(r, kind));
    if (!one) continue;
    if (more.every((r) => r.upper === one.upper && r.lower === one.lower)) out.push({ kind, for: typeof kind === "number" ? "decimals" : kind, places: typeof kind === "number" ? kind : null, upper: one.upper, lower: one.lower });
    else if (used.has(kind)) return null;
  }
  return out.some(({ kind }) => used.has(kind)) ? out.map(({ kind, ...rule }) => rule) : null;
}
