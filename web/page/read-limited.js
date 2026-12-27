// What limits a general tolerance to some sizes (#56): a range (OVER 100 MM), another value (HOLES ±0.1), a kind of feature or
// a material, in the lines around it. The page does not work out which sizes are meant: it asks. Original code.

import { tidy } from "./read-words.js";

const words = (list) => new RegExp(`(?<![A-ZÄÖÜß])(?:${list})(?![A-ZÄÖÜß])`, "i");
const RANGE = words("OVER|UP TO|UNDER|ABOVE|BELOW|BEYOND|BETWEEN|EXCEEDS?|EXCEEDING|(?:LESS|MORE) THAN|(?:GREAT|LARG|SMALL|LONG|SHORT)ER|INCL(?:USIVE)?|ÜBER|UNTER|BIS|AB");
const SIGNS = /[<>≤≥]|\d.*\b(?:MAX|MIN)\b/i;
const BOUND = String.raw`(\d+(?:[.,]\d+)?)`;
const UNIT = String.raw`(?: ?(?:MM|IN(?:CH(?:ES)?)?\.?|"))?`;
// A whole range line, optionally named. THRU needs both bounds: a hole marked just THRU is not a range.
const SPAN = new RegExp(String.raw`^\(?(?:(?:SIZES?|DIMENSIONS?|LENGTHS?) )?${BOUND}(?: ?(?:-|TO|THRU|THROUGH|\.{2,3}) ?${BOUND}${UNIT}|${UNIT} AND (?:MORE|UP))\)?$`, "i");
const PART = words("HOLES?|BORES?|SHAFTS?|SLOTS?|THREADS?|KEYWAYS?|CASTINGS?|FORGINGS?|WELD(?:S|ED|MENTS?)?|MACHINED|CAST|SURFACES?|ONLY|BOHRUNG(?:EN)?|WELLEN?"
  + "|STEEL|ALUMIN(?:I?UM)|BRASS|BRONZE|COPPER|TITANIUM|IRON|PLASTICS?|WOOD|SHEET METAL|STAHL|MESSING|KUNSTSTOFF");
// Another field of the title block, or a surface: the lines of the tolerance end here.
const OTHER = /^(?:MATERIAL|MAT'?L|WERKSTOFF|FINISH|OBERFL|PLATING|COATING|HEAT TREAT|TITLE|DWG|DRAWING (?:NO|NUMBER|TITLE)|PART (?:NO|NUMBER|NAME)|REV|SCALE|SHEET(?! METAL)|DATE|DRAWN|CHECKED|APPR|WEIGHT|BENENNUNG|MA(?:SS|ß)STAB)/i;
// How rough a surface may be, as a line of its own: SURFACES 63 RA UNLESS OTHERWISE NOTED, SURFACE FINISH 32. It says nothing about
// a length (#96). Taken as a whole or not at all: MACHINED SURFACES ±.1 and ON SURFACES 63 RA stay limits.
const FINE = String.raw`(?:R[AZ]|RMS|AA)`;
const ROUGH = new RegExp(String.raw`^(?:\d{1,2}[.)] )?(?:(?:ALL|MACHINED|OTHER) )*(?=.*(?:${FINE}|FINISH|ROUGHNESS|TEXTURE)\b)(?:SURFACES?|(?:SURFACE )?(?:FINISH|ROUGHNESS|TEXTURE))(?: (?:FINISH|ROUGHNESS|TEXTURE))?(?: (?:TO BE|IS|ARE))?[ :=]*(?:${FINE} ?)?\d+(?:[.,]\d+)? ?(?:[µμ] ?(?:M|IN)\.?|MICRO ?-?INCH(?:ES)?|MICRONS?)? ?${FINE}?(?: MAX\.?| OR BETTER)?(?:,? UNLESS OTHERWISE (?:NOTED|SPECIFIED|STATED|SHOWN|INDICATED))?\.?$`, "i");
const NUMBERED = /^\d{1,2}[.)] /; // a note of its own begins
const LINES = 12;
const MOST = 150; // of the nearest texts: a page can hold thousands on one place

const number = (s) => Number(s.replace(",", "."));
export function isRange(text) {
  const span = text.match(SPAN);
  return RANGE.test(text) || SIGNS.test(text) || Boolean(span && (span[2] === undefined || number(span[1]) < number(span[2])));
}

// `field`: another field begins; `first`: a note with its number begins.
const about = (o) => {
  const text = tidy(o.text);
  return { text, field: OTHER.test(text), first: NUMBERED.test(text) };
};

// The text that limits the value at `r`, or null. `texts`: those that can; `values`: the ones with a ± that was not taken;
// `isSize(o)`: it is a size of the drawing, whose words speak of itself.
export function limitOf(r, { texts, values, isSize }) {
  const aside = (o) => Math.max(o.x0 - r.x1, r.x0 - o.x1);
  const far = (o) => Math.abs(o.y - r.y) + Math.max(0, aside(o));
  const near = texts.filter((o) => o !== r && r.along[0] * o.along[0] + r.along[1] * o.along[1] > 0.999 && far(o) < 2.6 * LINES * r.size)
    .sort((a, b) => far(a) - far(b)).slice(0, MOST).map((o) => ({ ...about(o), o }));
  const says = ({ o, text, field }, close) => !field && !ROUGH.test(text) && (isRange(text) || values.has(o)
    || (close && !isSize(o) && Math.max(o.size / r.size, r.size / o.size) < 1.3 && PART.test(text)));
  const beside = near.find((n) => Math.abs(n.o.y - r.y) < 0.5 * r.size && aside(n.o) < 15 * r.size && says(n, aside(n.o) < 4 * r.size));
  if (beside) return beside.o;
  // Line by line, up and down, as long as they follow each other closely. Another field or note right there ends them, also
  // when what stands behind it is still near. The number of the own note stands in its first line: nothing above it counts.
  for (const up of [true, false]) {
    const gap = (n, a) => ((up ? 1 : -1) * (n.o.y - a.o.y)) / a.o.size;
    const next = (n, a, wide) => gap(n, a) > 0.5 && gap(n, a) < 2.6 && n.o.x0 < a.o.x1 + wide * a.o.size && n.o.x1 > a.o.x0 - wide * a.o.size;
    let row = [{ ...about(r), o: r }];
    for (let i = 0; i < LINES && row.length; i += 1) {
      const from = row.filter((a) => !up || !a.first).map((a) => [a, Math.min(2.6, ...near.filter((n) => (n.field || n.first) && next(n, a, 0)).map((n) => gap(n, a)))]);
      row = near.filter((n) => !row.includes(n) && !n.field && (up || !n.first) && from.some(([a, end]) => next(n, a, 2) && gap(n, a) <= end + 0.3));
      const found = row.find((n) => says(n, i === 0));
      if (found) return found.o;
    }
  }
  return null;
}
