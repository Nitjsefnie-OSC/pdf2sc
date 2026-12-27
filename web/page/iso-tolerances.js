// The limits for lengths behind the two standards that a drawing can name (#56), in mm, both ways the same.
// ISO 2768-1:1989, table 1, page 2, read in its Indian edition IS 2102 (Part 1):1993 (law.resource.org); for machined parts
// and sheet metal. ISO 13920:2023, table 1, page 2, read in the publisher's preview; for welded ones. Only the numbers that are needed;
// the sources and what is left out: docs/decisions/56-general-tolerance.md. Original code.

const TABLES = {
  2768: {
    least: 0.5, // below it the drawing says the tolerance at the size
    to: [3, 6, 30, 120, 400, 1000, 2000, 4000], // up to and with
    f: [0.05, 0.05, 0.1, 0.15, 0.2, 0.3, 0.5, null],
    m: [0.1, 0.1, 0.2, 0.3, 0.5, 0.8, 1.2, 2],
    c: [0.2, 0.3, 0.5, 0.8, 1.2, 2, 3, 4],
    v: [null, 0.5, 1, 1.5, 2.5, 4, 6, 8],
  },
  13920: {
    above: 2, // not at 2 itself
    to: [30, 120, 400, 1000, 2000, 4000, 8000, 12000, 16000, 20000, Infinity],
    A: [1, 1, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    B: [1, 2, 2, 3, 4, 6, 8, 10, 12, 14, 16],
    C: [1, 3, 4, 6, 8, 11, 14, 18, 21, 24, 27],
    D: [1, 4, 7, 9, 12, 16, 21, 27, 32, 36, 40],
  },
};

// {tolerance} of a size by a standard such as ISO 2768-mK or ISO 13920-B, or {none: why there is none here}.
export function byStandard(standard, { kind, value, unit }) {
  const [, number, kindOf] = standard.match(/^ISO (\d+)(?:-([A-Za-z]))?/) ?? [];
  const table = TABLES[number];
  if (!table) return { none: `this page does not know the values of ${standard}` };
  if (!table[kindOf]) return { none: `the drawing names ${standard} without its class` };
  if (kind === "angle") return { none: `${standard} gives it by the length of the shorter side: look it up there` };
  if (kind === "radius" && number === "2768") return { none: `${standard} has a table of its own for radii: look it up there` };
  if (unit !== "mm") return { none: `${standard} has its values in millimeters` };
  const limit = value < table.least || value <= table.above ? null : table[kindOf][table.to.findIndex((to) => value <= to)] ?? null;
  return limit === null ? { none: `${standard} has no value for this size` } : { tolerance: { upper: limit, lower: -limit } };
}
