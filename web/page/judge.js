// Measures a dimension on the page and says what is open about it (#2): missing, doubtful, corrected,
// does not fit. The page shows what it finds and changes nothing by itself. Why these margins:
// docs/decisions/2-web-page.md. Original code.

import { angle, circle, distance } from "./geometry.js";
import { plain, saysValue, unitSign } from "./values.js";

export const KINDS = { length: "Length", diameter: "Diameter", radius: "Radius", angle: "Angle", note: "Note" };
export const POINTS = { length: 2, diameter: 3, radius: 3, angle: 3, note: 1 };
const SHARE = 0.02; // of the value: what a print or a scan is stretched
const HAND = 0.002; // of the page's longer side: how well a hand sets a point

// Length on the page to true length; null while the scale is not known.
export const perPage = ({ scale }) => (scale ? scale.distance / distance(scale.from, scale.to) : null);

// What the points measure, in the unit of the dimension; null when that cannot be said.
export function measure({ kind, points }, drawing) {
  if (points.length !== POINTS[kind] || kind === "note") return null;
  if (kind === "angle") return angle(...points);
  const factor = perPage(drawing);
  if (!factor) return null;
  if (kind === "length") return distance(...points) * factor;
  const c = circle(...points);
  return c && c.radius * factor * (kind === "diameter" ? 2 : 1);
}

// How far value and measure may be apart before the page says that they do not agree.
export function margin({ kind, points, value }, drawing) {
  const hand = HAND * Math.max(drawing.page.width, drawing.page.height);
  if (kind === "angle") {
    const side = Math.min(distance(points[0], points[1]), distance(points[0], points[2]));
    return Math.max(1, (Math.atan2(hand, side) * 180) / Math.PI);
  }
  return Math.max(SHARE * value, hand * perPage(drawing) * (kind === "diameter" ? 2 : 1));
}

// true, false, or null when there is nothing to compare.
export function agrees(d, drawing) {
  const m = measure(d, drawing);
  if (m === null || d.value === null) return null;
  const off = Math.abs(m - d.value);
  // An angle can also be meant the long way round.
  return Math.min(off, d.kind === "angle" ? Math.abs(360 - m - d.value) : off) <= margin(d, drawing);
}

// What a person has to look at: [{flag, sign, text}]. The sign and the words say it, not only a color.
export function flags(d, drawing) {
  const out = [];
  if (d.kind !== "note" && d.value === null) {
    out.push({ flag: "missing", sign: "!", text: d.points.length ? "No value" : "Missing on the drawing" });
  }
  if (d.doubtful) out.push({ flag: "doubtful", sign: "?", text: "Not sure" });
  if (!d.confirmed) out.push({ flag: "unconfirmed", sign: "?", text: `Read by ${d.read_by.name ?? "a program"}, not confirmed` });
  if (agrees(d, drawing) === false) {
    out.push({ flag: "differs", sign: "≠", text: `Does not fit: measures ${plain(measure(d, drawing), 2)}${unitSign(d.unit)}` });
  }
  // Also a text that cannot be read as a value here, such as 120 mm after the drawing was set to inches.
  if (d.value !== null && !saysValue(d)) {
    out.push({ flag: "differs", sign: "≠", text: `Does not fit: the text says ${d.text}, the value is ${plain(d.value)}${unitSign(d.unit)}` });
  }
  if (d.corrected_from) {
    out.push({ flag: "corrected", sign: "✎", text: `Corrected, was ${d.corrected_from.text ?? "without a value"}` });
  }
  return out;
}

// The same for the text of the scale: what is wrong, or null.
export function scaleProblem({ scale, unit }) {
  if (!scale || saysValue({ text: scale.text, kind: "length", unit, value: scale.distance })) return null;
  return `The scale does not fit: its text says ${scale.text}, the value is ${plain(scale.distance)}${unitSign(unit)}. Mark a known length again.`;
}

export const isOpen = (list) => list.some(({ flag }) => flag !== "corrected");

// The sentence under the value field while the person types.
export function compare(d, drawing) {
  if (d.kind === "note") return null;
  if (d.points.length === 0) return { text: "This size has no place on the drawing." };
  const m = measure(d, drawing);
  if (m === null) return { text: "Not measured: the scale is not set (step 1)." };
  const measured = `Your marks measure ${plain(m, 2)}${unitSign(d.kind === "angle" ? "degree" : drawing.unit)}.`;
  if (d.value === null) return { text: measured };
  if (agrees(d, drawing)) return { text: `${measured} That fits.`, good: true };
  return {
    text: `${measured} That does not fit ${plain(d.value)}. Look again at the number, at your marks and at the scale. Some old drawings are not drawn to scale; then the number counts.`,
    bad: true,
  };
}
