// Reads a value as a person types it from a drawing: 40, 1.375, 12,5, 3 7/16, 3-7/16, 45° 30'. What can
// mean two things is an error with both ways to write it, never a guess (AGENTS.md). Original code.

const MAX = 1e6;
const bad = (error) => ({ error });
const HOW = "Type a number such as 40, 1.375 or 3 7/16.";

function decimal(s) {
  if (/^\d{1,3}(,\d{3})+$/.test(s)) {
    if (/^0,/.test(s)) return Number(s.replace(",", ".")); // 0,125 can only be a decimal comma
    return bad(`${s} can mean two numbers. Write ${s.replace(",", ".")} or ${s.replaceAll(",", "")}.`);
  }
  return /^(\d+([.,]\d*)?|[.,]\d+)$/.test(s) ? Number(s.replace(",", ".")) : bad(HOW);
}

function size(s) {
  const f = s.match(/^(?:(\d+)(?:\s+|\s*-\s*))?(\d+)\s*[/\u2044]\s*(\d+)$/);
  if (!f) return decimal(s);
  const [whole, top, bottom] = [Number(f[1] ?? 0), Number(f[2]), Number(f[3])];
  if (!bottom) return bad("A fraction cannot have 0 below its line.");
  if (f[1] && top >= bottom) return bad(`${top}/${bottom} is one or more. Write the whole number and the rest, such as 3 7/16.`);
  return whole + top / bottom;
}

function degrees(s) {
  const m = s.match(/^(\d+(?:[.,]\d+)?)\s*(?:°|deg(?:rees?)?)?\s*(?:(\d+(?:[.,]\d+)?)\s*['′])?\s*(?:(\d+(?:[.,]\d+)?)\s*(?:"|″|''))?$/i);
  if (!m) return bad("Type the angle in degrees, such as 45, 7.5 or 45° 30'.");
  const [d, min, sec] = [m[1], m[2] ?? "0", m[3] ?? "0"].map((x) => Number(x.replace(",", ".")));
  if (min >= 60 || sec >= 60) return bad("Minutes and seconds of an angle are below 60.");
  return d + min / 60 + sec / 3600;
}

// {value} or {error}. `kind` is the kind of the dimension, `unit` "mm" or "inch" (not for an angle).
export function parseValue(text, kind, unit) {
  let s = text.trim().replace(/\s+/g, " ");
  if (!s) return bad("Type the value that stands on the drawing.");
  let value;
  if (kind === "angle") value = degrees(s);
  else {
    // The signs that stand before and behind a number on a drawing, when they fit.
    const signs = { diameter: /^(?:ø|⌀|dia\.?|d)\s*|\s*dia\.?$/gi, radius: /^r\s*|\s*r(?:ad\.?)?$/gi }[kind];
    if (signs) s = s.replace(signs, "").trim();
    const written = s.match(/\s*(mm|inch|in\.?|"|″)$/i);
    if (written) {
      const its = written[1].toLowerCase() === "mm" ? "mm" : "inch";
      if (its !== unit) return bad(`This says ${its}, but the drawing is set to ${unit}. Change the unit in step 1, or type the number in ${unit}.`);
      s = s.slice(0, written.index);
    }
    value = size(s);
  }
  if (typeof value !== "number") return value;
  if (!(value > 0)) return bad("The value must be more than 0.");
  if (value > (kind === "angle" ? 360 : MAX)) return bad("The value is too large.");
  return { value };
}

function signed(s) {
  const m = s.trim().match(/^([+-]?)\s*(.+)$/);
  const n = m ? size(m[2].trim()) : bad(HOW);
  return typeof n === "number" ? (m[1] === "-" ? -n : n) : n;
}

// {tolerance: {upper, lower} or null} or {error}: "±0.1", "0.1", "+0.1 -0.05", "+0.1/-0.05", "+0.2 +0.1".
export function parseTolerance(text) {
  const s = text.trim().replace(/[\u2212\u2013]/g, "-").replace(/\+\s*\/?\s*-(?=\s*[\d.,])/, "±");
  if (!s) return { tolerance: null };
  const wrong = bad("Type the tolerance such as ±0.1 or +0.1 -0.05, or leave it empty.");
  const one = s.match(/^±?\s*([\d.,/ ]+)$/);
  if (one) {
    const n = size(one[1].trim());
    return typeof n === "number" ? { tolerance: { upper: n, lower: n ? -n : 0 } } : wrong;
  }
  const two = s.match(/^([+-]?\s*[\d.,/]+)\s*[/ ;]?\s*([+-]?\s*[\d.,/]+)$/);
  if (!two) return wrong;
  const [a, b] = [signed(two[1].replace(/\/$/, "")), signed(two[2])];
  if (typeof a !== "number" || typeof b !== "number") return wrong;
  return { tolerance: { upper: Math.max(a, b), lower: Math.min(a, b) } };
}

// A number for a person: at most four decimals, no zeros at the end.
export const plain = (n, digits = 4) => String(Number(n.toFixed(digits)));

export function showTolerance(t) {
  if (!t) return "";
  if (t.upper === -t.lower) return `±${plain(t.upper)}`;
  const sign = (n) => (n > 0 ? `+${plain(n)}` : plain(n));
  return `${sign(t.upper)} ${sign(t.lower)}`;
}

export const unitSign = (unit) => ({ mm: " mm", inch: " inch", degree: "°" })[unit] ?? "";

// "3 7/16 inch (3.4375)", "Ø9 mm", "R5 mm", "45°"; for a note its text.
export function showValue(d) {
  if (d.kind === "note") return d.text;
  if (d.value === null) return d.text ?? "no value";
  // Only the number, without the signs that are added again: "Ø 9" is not shown as "Ø 9 (9 mm)".
  const text = d.text.replace(/^\s*[Ø⌀R]\s*|\s*(?:°|mm|inch|")?\s*$/gi, "");
  const before = { diameter: "Ø", radius: "R" }[d.kind] ?? "";
  if (/^[\d.,]+$/.test(text)) return `${before}${text}${unitSign(d.unit)}`;
  return `${d.text.trim()} (${plain(d.value)}${unitSign(d.unit)})`;
}
