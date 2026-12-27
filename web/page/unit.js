// The unit of the drawing (#30): which one is filled in at first, why, and how large the part is with it, in both
// units, because a wrong one makes a part 25.4 times too large or too small. plugin/src/unit.rs says the same size.
// Why so: docs/decisions/30-unit.md. Original code.

import { plain } from "./values.js";

export const WORDS = { mm: "millimeters", inch: "inches" };
const KEY = "pdf2sc.unit"; // all that the page keeps in the browser

// A browser can refuse to keep anything: then nothing is known from last time.
export function remember(unit) {
  try {
    localStorage.setItem(KEY, unit);
  } catch { /* the page works without it */ }
}

function lastTime() {
  try {
    const unit = localStorage.getItem(KEY);
    return Object.hasOwn(WORDS, unit) ? unit : null;
  } catch {
    return null;
  }
}

// {unit, unit_from} for a page (docs/format.md). `result`: what was read on it. `before`: the drawing as it was on
// another page of the same file. What the person chose there counts here too, and what stood there is no guess.
export function firstUnit({ unit, scale }, before = {}) {
  const same = { unit: before.unit, unit_from: before.unit_from };
  if (same.unit_from === "person") return same;
  // The title block and the lengths can say it together, without its name (read.js, weigh).
  const own = unit ?? (scale?.state === "unit" ? scale.unit : null);
  if (own) return { unit: own, unit_from: "drawing" };
  if (same.unit_from === "drawing") return same;
  const last = lastTime();
  return last ? { unit: last, unit_from: "last_time" } : { unit: "mm", unit_from: "default" };
}

// Why it is this unit: {text, check}. `check`: the person should look at it. `result`: what was read, if anything.
export function why({ unit, unit_from: from }, result) {
  const own = result?.unit;
  const other = own && own !== unit ? ` The drawing says ${WORDS[own]}, please check.` : "";
  let missing = "Not on the drawing, please check.";
  if (result?.units?.length > 1) missing = "The drawing names both units, please check.";
  else if (result && result.state !== "read") missing = "The page cannot read it here, please check.";
  const byScale = !own && result?.scale.state === "unit" && result.scale.unit === unit;
  const text = {
    person: "You chose it.",
    drawing: byScale ? "From the drawing: only with it the lengths fit the scale." : "From the drawing.",
    last_time: `As last time. ${missing}`,
    default: missing,
  }[from] ?? "From your saved work.";
  return { text: text + other, check: Boolean(other) || ["last_time", "default"].includes(from) };
}

// The largest size that is known, in both units: "50 mm wide (1.97 in)"; "" when there is none. Numbers that
// a program joined to no line, and radii, count only when there is nothing else. A length that lies level on the drawing is a width; of others nobody knows.
export function overall(dimensions, { unit, turn }) {
  const known = dimensions.filter((d) => ["length", "diameter", "radius"].includes(d.kind) && d.value);
  const across = known.filter((d) => d.kind !== "radius");
  const list = [across.filter((d) => d.points.length || d.read_by.who === "person"), across, known].find((l) => l.length);
  if (!list) return "";
  const big = list.reduce((a, b) => (b.value > a.value ? b : a));
  const [p, q] = big.points;
  const level = big.points.length === 2 && Math.abs(Math.sin(Math.atan2(q[1] - p[1], q[0] - p[0]) + (turn * Math.PI) / 180)) < 0.1;
  const way = { diameter: "across", radius: "in radius" }[big.kind] ?? (level ? "wide" : "long");
  const other = unit === "mm" ? big.value / 25.4 : big.value * 25.4;
  const [own, second] = unit === "mm" ? ["mm", "in"] : ["in", "mm"];
  return `${plain(big.value)} ${own} ${way} (${plain(other, other < 0.1 ? 4 : 2)} ${second})`;
}

const FROM = { person: ", chosen by you", drawing: ", from the drawing", last_time: ", filled in as last time: please check", default: ", filled in: please check" };

// The line before the work is saved, with the text of `overall`. The plugin says the same before it makes anything.
export function unitLine(drawing, size) {
  return `The drawing is in ${WORDS[drawing.unit]}${FROM[drawing.unit_from] ?? ""}.${size ? ` Largest size: ${size}.` : ""}`;
}
