// A number that knows how it follows from the sizes of a drawing (#31): its value, the way to it in one line
// ("94 - 46 - 34"), which sizes are in it, and how far the rounding of those sizes can move it. School arithmetic.
// Original code.

const RAD = Math.PI / 180;

// For a person: at most `digits` decimals, no zeros at the end.
export const show = (n, digits = 2) => String(Number(n.toFixed(digits)));

const make = (terms) => ({
  terms,
  value: [...terms.values()].reduce((s, { n, value }) => s + n * value, 0),
  slack: [...terms.values()].reduce((s, { n, slack }) => s + Math.abs(n) * slack, 0),
  uses: new Set([...terms.values()].flatMap(({ uses }) => [...uses])),
});

export const nothing = () => make(new Map());
// `key` tells equal terms, `text` is what the person reads.
const atom = (key, value, text, uses, slack) => make(new Map([[key, { n: 1, value, text, uses, slack }]]));
export const sizeSum = ({ id, value, text }, slack) => atom(id, value, text, new Set([id]), slack);

export function plus(a, b, sign = 1) {
  const terms = new Map([...a.terms].map(([k, t]) => [k, { ...t }]));
  for (const [k, t] of b.terms) {
    const n = (terms.get(k)?.n ?? 0) + sign * t.n;
    if (Math.abs(n) < 1e-9) terms.delete(k);
    else terms.set(k, { ...t, n });
  }
  return make(terms);
}
export const minusOf = (a) => plus(nothing(), a, -1);
export const sizeOf = (a) => (a.value < 0 ? minusOf(a) : a);

export function textOf({ terms }) {
  const all = [...terms.values()].sort((a, b) => (a.n < 0) - (b.n < 0));
  if (!all.length) return "0";
  return all.map(({ n, text }, i) => `${n < 0 ? (i ? " - " : "-") : i ? " + " : ""}${Math.abs(n) === 1 ? "" : `${show(Math.abs(n))} x `}${text}`).join("");
}

const uses = (...all) => new Set(all.flatMap((a) => [...a.uses]));
const key = (what, ...all) => `${what}(${all.map((a) => [...a.terms].map(([k, t]) => `${t.n}*${k}`).join("+")).join(",")})`;
// A sum of one term is shown as it is, another as its value.
const short = (a) => (a.terms.size === 1 && [...a.terms.values()][0].n === 1 ? textOf(a) : show(a.value));
const degrees = (a) => `${show(a.value)}°`;

export const times = {
  // Of a slope: how far it goes level and upright, from its length and its angle to the level.
  cos: (long, angle) => atom(key("cos", long, angle), long.value * Math.cos(angle.value * RAD), `${short(long)} x cos ${degrees(angle)}`, uses(long, angle), long.slack + Math.abs(long.value * Math.sin(angle.value * RAD)) * angle.slack * RAD),
  sin: (long, angle) => atom(key("sin", long, angle), long.value * Math.sin(angle.value * RAD), `${short(long)} x sin ${degrees(angle)}`, uses(long, angle), long.slack + Math.abs(long.value * Math.cos(angle.value * RAD)) * angle.slack * RAD),
  // Upright from level, and the other way.
  tan: (level, angle) => atom(key("tan", level, angle), level.value * Math.tan(angle.value * RAD), `${short(level)} x tan ${degrees(angle)}`, uses(level, angle), level.slack * Math.tan(angle.value * RAD) + (level.value / Math.cos(angle.value * RAD) ** 2) * angle.slack * RAD),
  cot: (upright, angle) => atom(key("cot", upright, angle), upright.value / Math.tan(angle.value * RAD), `${short(upright)} / tan ${degrees(angle)}`, uses(upright, angle), upright.slack / Math.tan(angle.value * RAD) + (upright.value / Math.sin(angle.value * RAD) ** 2) * angle.slack * RAD),
};

// The third side of a triangle with a right angle: from the longest one and another, and from the two others.
export function legOf(long, other) {
  const square = long.value ** 2 - other.value ** 2;
  if (!(square > 0)) return null;
  const value = Math.sqrt(square);
  return atom(key("leg", long, other), value, `√(${short(long)}² - ${short(other)}²)`, uses(long, other), (long.value * long.slack + other.value * other.slack) / value);
}
export function longOf(a, b) {
  const value = Math.hypot(a.value, b.value);
  return atom(key("long", a, b), value, `√(${short(a)}² + ${short(b)}²)`, uses(a, b), (a.value * a.slack + b.value * b.slack) / value);
}

// The angle of a slope to the level, in degrees, from how far it goes both ways.
export function slopeOf(level, upright) {
  const square = level.value ** 2 + upright.value ** 2;
  return atom(key("slope", level, upright), Math.atan2(upright.value, level.value) / RAD, `the angle of ${short(upright)} to ${short(level)}`, uses(level, upright), (level.value * upright.slack + upright.value * level.slack) / square / RAD);
}
// So many degrees that no size gives.
export const turned = (value) => (value ? atom(`plain ${value}`, value, `${show(value)}°`, new Set(), 0) : nothing());
