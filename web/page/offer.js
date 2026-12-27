// Offers a number for what was measured (#32): one that was read from the drawing, or else a whole one, when it is
// near. It is only a question: nothing stands in the field before the person presses it. Original code.

import { distance } from "./geometry.js";
import { margin, measure } from "./judge.js";
import { parseValue, plain, unitSign } from "./values.js";
import { $, app } from "./work.js";

const NEAR = 0.4; // to a whole number: 7.5 is near none

// {text, measured} or null. `reading`: what the page read (read.js), or null.
export function offerFor({ kind, points }, drawing, reading) {
  const m = measure({ kind, points }, drawing);
  if (!m) return null;
  const off = margin({ kind, points, value: m }, drawing);
  const middle = [0, 1].map((i) => points.reduce((sum, p) => sum + p[i], 0) / points.length);
  const read = [
    ...(reading?.sizes ?? []).filter((s) => s.kind === kind && s.value !== null).map(({ text, value, at }) => ({ text, value, at })),
    ...(reading?.others ?? []).filter(({ why }) => why === "note").map(({ text, box }) => ({ text, value: parseValue(text, kind, drawing.unit).value, at: box[0] })),
  ].filter(({ value }) => value !== undefined && Math.abs(value - m) <= off);
  // Of several numbers that fit, the one that stands nearest to the marks.
  read.sort((a, b) => distance(a.at, middle) - distance(b.at, middle));
  const whole = Math.round(m);
  const text = read[0]?.text ?? (whole > 0 && Math.abs(whole - m) <= Math.min(NEAR, off) ? String(whole) : null);
  return text && { text, measured: m };
}

// Shows the offer for the form's dimension while its field is empty, and then says whether there is one.
export function showOffer(d) {
  const { drawing } = app.work;
  const found = d.kind === "note" || $("value").value.trim() ? null : offerFor(d, drawing, app.reading?.result);
  const button = $("offer");
  button.hidden = !found;
  button.textContent = "";
  if (!found) return false;
  const sign = unitSign(d.kind === "angle" ? "degree" : drawing.unit);
  const said = /^[\d.,]+$/.test(found.text) ? `${found.text}${sign}` : found.text;
  const measured = `${plain(found.measured, 2)}${sign}`;
  button.textContent = measured === said ? `${said} measured. Take it?` : `${measured} measured: ${said}?`;
  button.onclick = () => {
    $("value").value = found.text;
    $("value").dispatchEvent(new Event("input"));
    $("add").focus({ preventScroll: true });
  };
  return true;
}
