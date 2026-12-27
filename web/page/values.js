// Reads a value as a person types it from a drawing: 40, 1.375, 12,5, 3 7/16, 3-7/16, 45° 30'. What can
// mean two things is an error with the ways to write it, never a guess (AGENTS.md): each pattern takes
// the whole text or nothing, so that no number is cut into another one. Original code.

const MAX = 1e6;
const LEAST = 1e-6; // of a tolerance that is not 0: a smaller one would be shown as 0
const PARTS = [2, 4, 8, 16, 32, 64, 128]; // how an inch is divided on a drawing
const bad = (error) => ({ error });
const HOW = "Type a number such as 40, 1.375 or 3 7/16.";
const ANGLE = "Type the angle in degrees, such as 45, 7.5 or 45° 30'.";
const TOLERANCE = "Type the tolerance such as ±0.1 or +0.1 -0.05, or leave it empty.";

// The quotes of a phone's keyboard and the long minus signs become the plain ones, and spaces single.
const simple = (text) => text.trim().replace(/\s+/g, " ").replace(/[\u2018\u2019\u2032]/g, "'").replace(/[\u201c\u201d\u2033]/g, '"').replace(/[\u2010-\u2013\u2212]/g, "-");

function decimal(s) {
  if (/^0,\d+$/.test(s)) return Number(s.replace(",", ".")); // 0,125 can only be a decimal comma
  if (/^\d{1,3},\d{3}$/.test(s)) return bad(`${s} can mean two numbers. Write ${s.replace(",", ".")} or ${s.replace(",", "")}.`);
  return /^(\d+([.,]\d*)?|[.,]\d+)$/.test(s) ? Number(s.replace(",", ".")) : bad(HOW);
}

function size(s) {
  const f = s.match(/^(?:(\d+)(?: | ?- ?))?(\d+) ?[/\u2044] ?(\d+)$/);
  if (!f) return decimal(s);
  const [whole, top, bottom] = [Number(f[1] ?? 0), Number(f[2]), Number(f[3])];
  if (!bottom) return bad("A fraction cannot have 0 below its line.");
  if (f[1] && top >= bottom) return bad(`${top}/${bottom} is one or more. Write the whole number and the rest, such as 3 7/16.`);
  if (f[1] && !whole) return bad(`Write ${top}/${bottom} without the 0 before it.`);
  // 630/620 are the two limits of a size and no fraction.
  if ((top >= 10 || top >= bottom) && !PARTS.includes(bottom)) return bad(`${s} can be a fraction or two limits. Write a fraction as a decimal number. Of two limits, type the upper one, and the difference as its tolerance.`);
  return whole + top / bottom;
}

// Minutes and seconds only behind the degrees: 30' alone is not cut into 3 degrees and 0 minutes.
function degrees(s) {
  if (/^[\d.,]+ ?['"]/.test(s)) return bad(`This has no degrees. Write them before the minutes, such as 0° ${s}`);
  const m = s.match(/^([\d.,]+)(?: ?(?:°|º|deg(?:rees?)?\.?|(?= \d))(?: ?([\d.,]+) ?'(?!'))?(?: ?([\d.,]+) ?(?:"|''))?)?$/i);
  if (!m) return bad(ANGLE);
  const parts = m.slice(1).map((x) => (x === undefined ? 0 : decimal(x)));
  const wrong = parts.find((x) => typeof x !== "number");
  if (wrong) return wrong.error === HOW ? bad(ANGLE) : wrong;
  const [d, min, sec] = parts;
  if (min >= 60 || sec >= 60) return bad("Minutes and seconds of an angle are below 60.");
  if ((d % 1 && (min || sec)) || (min % 1 && sec)) return bad("Only the last part of an angle can have decimals, such as 45° 30.5'.");
  return d + min / 60 + sec / 3600;
}

// The signs that stand before and behind a number on a drawing, when they fit the kind.
const SIGNS = {
  diameter: [/^(?:[ø⌀]|dia\.?|d) ?/i, / ?dia\.?$/i],
  radius: [/^r ?/i, / ?r(?:ad\.?)?$/i],
};
const UNIT = / ?(mm|inch|in\.?|")$/i;

// Where the person puts what is no number, in the steps by hand. The list of a flat part has other fields (flat-typed.js).
const FIELDS = {
  unit: "in step 1",
  times: (before, n) => `Type only the number behind ${before}, and ${n} under "How many times".`,
  limits: "These are two limits. Type the upper one here, and as its tolerance 0 and the difference, such as 0 -0.01.",
  tolerance: 'Type only the number here, and its tolerance under "Tolerance".',
};

// What often stands beside a number on a drawing, and where the person can put it.
function where(s, fields) {
  const times = s.match(/^(\d+) ?[x×] ?(?=\S)/i);
  if (times && !s.includes("°")) return fields.times(times[0].trim(), times[1]);
  if (/^[\d.,]+ ?[/-] ?[\d.,]+$/.test(s)) return fields.limits;
  if (/[±+]|\d ?-/.test(s)) return fields.tolerance;
  return HOW;
}

// {value} or {error}. `kind` is the kind of the dimension, `unit` "mm" or "inch" (not for an angle).
export function parseValue(text, kind, unit, fields = FIELDS) {
  let s = simple(text);
  if (!s) return bad("Type the value that stands on the drawing.");
  let value;
  if (kind === "angle") value = degrees(s);
  else {
    if (kind === "diameter" && /^dia\.\d/i.test(s)) return bad(`${s} can mean two numbers. Write Ø${s.slice(3)} or Ø${s.slice(4)}.`);
    for (const sign of SIGNS[kind] ?? []) s = s.replace(sign, "");
    const written = s.match(UNIT);
    if (written) {
      const its = written[1].toLowerCase() === "mm" ? "mm" : "inch";
      if (its !== unit) return bad(`This says ${its}, but the drawing is set to ${unit}. Change the unit ${fields.unit}, or type the number in ${unit}.`);
      s = s.slice(0, written.index);
    }
    value = size(s);
    if (value.error === HOW) value = bad(where(s, fields));
  }
  if (typeof value !== "number") return value;
  if (!(value > 0)) return bad("The value must be more than 0.");
  if (value > (kind === "angle" ? 360 : MAX)) return bad("The value is too large.");
  return { value };
}

function limit(s) {
  const n = /\d ?-/.test(s) ? bad(HOW) : size(s); // 1-1/16 can be 1 and 1/16, or +1 and -1/16
  if (typeof n !== "number") return n.error === HOW ? bad(TOLERANCE) : n;
  if (n > MAX) return bad("The tolerance is too large.");
  return n && n < LEAST ? bad("The tolerance is too small.") : n;
}

const NUMBER = String.raw`(?:\d+ )?\d+ ?[/\u2044] ?\d+|\d+[.,]?\d*|[.,]\d+`;
const LIMIT = String.raw`[+-] ?(?:${NUMBER})|0+(?:[.,]0*)?|[.,]0+`; // with its sign; only 0 needs none
const TWO = new RegExp(String.raw`^(${LIMIT})( ?[/;] ?| |(?=[+-]))(${LIMIT})$`);

// The unit behind each limit, when it is the one of the size: ±0.5° of an angle, ±0.1 mm of a length.
const BEHIND = { degree: / ?(?:°|º|deg\.?)(?= |\/|;|[+-]|$)/gi, mm: / ?mm(?= |\/|;|[+-]|$)/gi, inch: / ?(?:inch|in\.?|")(?= |\/|;|[+-]|$)/gi };

// {tolerance: {upper, lower} or null} or {error}: "±0.1", "0.1", "+0.1 -0.05", "+0.1/-0.05", "+0.2 +0.1", "+0.1 0".
// `unit`: "mm", "inch" or "degree", as the size has it.
export function parseTolerance(text, unit = null) {
  const own = BEHIND[unit] ? simple(text).replace(BEHIND[unit], "") : simple(text);
  const s = own.replace(/^\+ ?\/? ?- ?(?=[\d.,])/, "±");
  if (!s) return simple(text) ? bad(TOLERANCE) : { tolerance: null };
  const other = s.match(/\d ?(°|º|deg|mm|inch|in\b|"|')/i);
  if (other) return bad(`The tolerance says ${other[1]}${unit ? `, but the size is in ${{ mm: "mm", inch: "inches", degree: "degrees" }[unit]}` : ""}. Type only its numbers, such as ±0.1.`);
  const two = s.match(TWO);
  if (two) {
    const [, first, between, second] = two;
    if (/^[+-] ?\d+$/.test(first) && /^- ?\d+ ?[/\u2044]/.test(second) && (!between || second[1] === " ")) {
      return bad(`${s} can mean two things. Write the two limits as ${first} ${second.replace(" ", "")}, with a space between them.`);
    }
    const [a, b] = [first, second].map((x) => {
      const n = limit(x.replace(/^[+-] ?/, ""));
      return n && x[0] === "-" && typeof n === "number" ? -n : n;
    });
    for (const n of [a, b]) if (typeof n !== "number") return n;
    return { tolerance: { upper: Math.max(a, b), lower: Math.min(a, b) } };
  }
  const [, sign, rest] = s.match(/^([±+-]?) ?(.*)$/);
  const n = limit(rest);
  if (typeof n !== "number") return n;
  if (sign === "+" || sign === "-") {
    return bad(`This is only one limit. Write both, such as ${sign === "+" ? `+${rest} 0` : `0 -${rest}`}, or ±${rest} when it is the same both ways.`);
  }
  return { tolerance: { upper: n, lower: n ? -n : 0 } };
}

// A number for a person: at most four decimals, no zeros at the end.
export const plain = (n, digits = 4) => String(Number(n.toFixed(digits)));

// With all its decimals: the form shows this text again, and what it then reads from it is saved.
export function showTolerance(t) {
  if (!t) return "";
  const all = (n) => n.toFixed(12).replace(/\.?0+$/, "");
  if (t.upper === -t.lower) return `±${all(t.upper)}`;
  const sign = (n) => (n > 0 ? `+${all(n)}` : all(n));
  return `${sign(t.upper)} ${sign(t.lower)}`;
}

export const unitSign = (unit) => ({ mm: " mm", inch: " inch", degree: "°" })[unit] ?? "";

// Whether the text of a dimension, read again in its unit, is its value.
export function saysValue({ text, kind, unit, value }) {
  const read = parseValue(text, kind, unit).value;
  return read !== undefined && Math.abs(read - value) <= 1e-6 * value;
}

// "3 7/16 (3.4375 inch)", "Ø9 mm", "R5 mm", "45°"; for a note its text.
// "4 x" before a size; "" when it is there once, or when the text of a note says it already: 4X M6, 3/8-16 threads 5x.
// The 8 of M8 x 1.25 and the 20 of TR 20 x 4 are sizes and say no count.
export const showCount = ({ kind, count, text }) => (count > 1 && !(kind === "note" && new RegExp(String.raw`(?<![\d.,/#a-z]|\b(?:m|tr) )${count} ?(?:[x×]|(?:places?|plcs?|(?:clearance )?holes?)(?![a-z]))`, "i").test(text ?? "")) ? `${count} x` : "");

// Short, as it stands on the drawing, for its tag there: "120", "Ø30", "4x Ø9", "45°", "3 7/16".
export function showShort(d) {
  const count = showCount(d).replace(" x", "x ");
  const text = d.kind === "note" || d.value === null || !saysValue(d) ? d.text ?? "no value"
    : d.kind === "angle" ? `${d.text.trim()}${/[°º]|deg/i.test(d.text) ? "" : "°"}`
    : `${{ diameter: "Ø", radius: "R" }[d.kind] ?? ""}${d.text.replace(ADDED, "")}`;
  const all = [...`${count}${text.trim()}`];
  return all.length > 18 ? `${all.slice(0, 17).join("")}...` : all.join("");
}

const ADDED = /^\s*[Ø⌀R]\s*|\s*(?:°|mm|inch|")?\s*$/gi; // that are added again

export function showValue(d) {
  if (d.kind === "note") return d.text;
  if (d.value === null) return d.text ?? "no value";
  // Only the number, without the signs that are added again: "Ø 9" is not shown as "Ø 9 (9 mm)". A
  // text that is not the value is shown as it is, with the value beside it.
  const text = d.text.replace(ADDED, "");
  const before = { diameter: "Ø", radius: "R" }[d.kind] ?? "";
  if (/^[\d.,]+$/.test(text) && saysValue(d)) return `${before}${text}${unitSign(d.unit)}`;
  return `${d.text.trim()} (${plain(d.value)}${unitSign(d.unit)})`;
}
