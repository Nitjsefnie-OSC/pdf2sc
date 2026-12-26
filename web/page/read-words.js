// What a text of a CAD drawing says (#6): a size with its sign, count and tolerance, a thread, a depth, or no
// size at all. A pattern takes the whole text or nothing: what is left over is never dropped in silence. The
// numbers go through the same rules as those that a person types (values.js). Original code.

import { parseTolerance, parseValue } from "./values.js";

const NUMBER = String.raw`(?:\d+[ -]\d+ ?[/\u2044] ?\d+|\d+ ?[/\u2044] ?\d+|\d+[.,]\d+(?:[.,]\d+)?|\d+\.?|[.,]\d+)`;
const SIGN = String.raw`(?:Ø|SØ|SR|R|DIA\.?|□)`;
const TOLERANCE = String.raw`(?:± ?${NUMBER}|[+-] ?${NUMBER} ?/? ?[+-] ?${NUMBER})`;
const BEHIND = String.raw`DIA\.?|RAD\.?|R|THRU(?: ALL)?|TYP\.?|REF\.?|MAX\.?|MIN\.?|BSC\.?|BASIC|HOLES?|PLACES?|PLCS?\.?|EQ\.? ?SP\.?|EQUALLY SPACED|[A-HJ-NP-Z]{1,2}\d{1,2}|B\.?C\.?`;
const SIZE = new RegExp(String.raw`^(?:(?<count>\d{1,3}) ?(?:[X×](?= ?[Ø.\dRS□(])|(?:HOLES?|PLACES?|PLCS?\.?)(?= )) ?)?(?<sign>${SIGN})? ?(?<number>${NUMBER})(?<degree> ?(?:°|DEG\.?)(?: ?\d+ ?')?(?: ?\d+ ?")?)?(?<unit> ?(?:MM|INCH|IN\.?|"))? ?(?<tolerance>${TOLERANCE})?(?: ?°)?(?<behind>(?: ?,? ?(?:${BEHIND})(?![A-Z]))*)(?: ?\(?(?<times>\d{1,3}) ?(?:X|PLACES?|PLCS?\.?|HOLES?)\)?)?$`);
const THREAD = /^(?:\d{1,3} ?[X×] ?)?(?:M\d+(?:[.,]\d+)?(?: ?[X×] ?\d+(?:[.,]\d+)?)?(?: ?-? ?\d[A-Za-z]{1,2})?|(?:#?\d+|\d+\/\d+|\d+[ -]\d+\/\d+|\d*\.\d+) ?- ?\d+(?:\.\d+)? ?-? ?(?:UN[A-Z]*|N[CFS]|NPT[A-Z]*|ACME)\b.*|\d+\/\d+ ?(?:NPT[A-Z]*|BSP[A-Z]*)\b.*|G ?\d+\/\d+|TR ?\d+ ?[X×] ?\d+)(?: ?(?:TAP|THRU|LH|RH|TYP|REF).*)?$/i;
const DEPTH = new RegExp(String.raw` ?(?:↧ ?(?<a>${NUMBER})|[X×]? ?(?<b>${NUMBER}) ?(?:DEEP|DP\.?|DEPTH))(?<more> (?:MIN|MAX)\.?)?$`);
const CHAMFER = new RegExp(String.raw`^(?:\d{1,3} ?[X×] ?)?(?:${NUMBER} ?[X×] ?${NUMBER} ?°|\d*[./,]\d+ ?[X×] ?${NUMBER})(?: .*)?$|CHAM`, "i");
// A size among other words: DRILL .213, .256 TO PIN, .7500 (.745).
const AMONG = new RegExp(String.raw`^(?<before>[A-Z][A-Z .]{1,24} )?(?<size>(?:\d{1,3} ?[X×] ?)?${SIGN}? ?${NUMBER}(?: ?${TOLERANCE})?(?: ?(?:°|")(?![\d]))?)(?<words>[ ,;(-].{1,50})?$`);

const tidy = (s) => s.replace(/\s+/g, " ").replace(/[\u2300\u2205\u00f8\u03a6\u03c6\u0278]/g, "Ø").replace(/[\u2010-\u2013\u2212]/g, "-").replace(/\u00ba/g, "°").replace(/\+ ?\/ ?- ?/g, "±")
  .replace(/%%c/gi, "Ø").replace(/%%d/gi, "°").replace(/%%p/gi, "±").trim();

// A letter that no person can read here: a sign of a font without a name, or a hole in the text.
export const strange = (s) => /[\ue000-\uf8ff\ufffd\u0000-\u0008\u000e-\u001f]/.test(s);

const note = (about, text) => [{ kind: "note", about, text, value: null, tolerance: null, count: 1, others: [], hints: [], sure: 0.95 }];

function tolerance(r, m) {
  if (r.limits) {
    const [a, b] = r.limits.map((s) => s.replace(/ /g, ""));
    return `${a} ${b}`;
  }
  return m.groups.tolerance?.replace(/^([+-]) ?/, "$1").replace(/ ?\/ ?(?=[+-])/, " ").replace(/([\d.,]) ?([+-]) ?/, "$1 $2") ?? "";
}

// 1,250 can be two numbers: both are shown, and the person says which.
const comma = (s) => (/^\d{1,3},\d{3}$/.test(s) && !/^0,/.test(s) ? [s.replace(",", "."), s.replace(",", "")] : []);

function size(r, text, unit) {
  const reference = /^\(.*\)$/.test(text);
  const m = text.replace(/^\((.*)\)$/, "$1").match(SIZE);
  if (!m) return null;
  const { count, sign = "", degree, unit: own = "", behind = "", times } = m.groups;
  const number = m.groups.number.replace(/ ?[/\u2044] ?/, "/").replace(/-(?=\d+\/)/, " ");
  const hints = [];
  let sure = 0.98;
  const doubt = (by, hint) => {
    sure *= by;
    hints.push(hint);
  };
  const angle = Boolean(degree);
  const kind = angle ? "angle" : /Ø|DIA/.test(sign + behind) ? "diameter" : /R$/.test(sign) || /\bR(?:AD\.?)?(?![A-Z])/.test(behind.replace(/REF/, "")) ? "radius" : "length";
  const plain = angle ? `${number}${degree.replace(/ /g, "").replace(/DEG\.?/, "°")}` : `${{ diameter: "Ø", radius: "R" }[kind] ?? ""}${number}${own.replace(/^ ?(?=")/, "")}`.replace(/(\d)(MM|IN)/, "$1 $2").toLowerCase().replace("ø", "Ø").replace("r", "R");
  const others = comma(number);
  const { value = null, error } = parseValue(plain, kind, unit ?? (/mm/i.test(own) ? "mm" : "inch"));
  if (error) doubt(0.3, error);
  let limits = tolerance(r, m);
  let parsed = limits ? parseTolerance(limits) : { tolerance: null };
  if (r.pair && value) {
    // Two limits: the upper one is the size, the lower one its tolerance.
    const [a, b] = r.pair.map((s) => Number(s.replace(",", ".")));
    const digits = Math.max(...r.pair.map((s) => s.split(/[.,]/)[1]?.length ?? 0));
    if (a >= b) parsed = parseTolerance(`0 -${(a - b).toFixed(digits)}`);
    else parsed = parseTolerance(`+${(b - a).toFixed(digits)} 0`);
    limits = `${r.pair[0]} / ${r.pair[1]}`;
    doubt(0.95, `Two limits stand here, ${r.pair[0]} and ${r.pair[1]}. The part is built with ${r.pair[0]}, the other one is its tolerance.`);
  }
  if (parsed.error) doubt(0.4, `The tolerance ${limits} is not read.`);
  if (/\d[A-HJ-NP-Z]{1,2}\d|(?:^| )[A-HJ-NP-Z]{1,2}\d{1,2}/.test(behind)) doubt(0.9, `A fit stands beside it: ${behind.trim()}. Its limits are not read.`);
  if (/TYP/.test(behind)) doubt(0.95, "Typical (TYP): it counts for more places than this one. How many is not said.");
  if (/MAX|MIN/.test(behind)) doubt(0.9, `Only a limit: ${/MAX/.test(behind) ? "at most" : "at least"} this size.`);
  if (/^□/.test(sign)) doubt(0.9, "A square: this size counts both ways.");
  if (/^S/.test(sign)) hints.push("Of a ball (S).");
  const n = Number(count ?? times ?? 1);
  if (behind.match(/HOLES?|PLACES?|PLCS?/) && !count && !times) doubt(0.8, "How many times is not read.");
  return [{ kind, about: null, text: plain, value, tolerance: parsed.tolerance ?? null, count: n >= 1 ? n : 1, others, hints, sure, reference: reference || /REF/.test(behind), signed: Boolean(sign) || angle || kind !== "length" }];
}

// The readings of a run: one, or a hole and its depth; null when it is no size. `unit` can be null.
export function readRun(r, unit) {
  const both = tidy([r.text, r.after].filter(Boolean).join(" "));
  // The same size in a second unit, in square brackets: .313[7.95].
  const inside = both.match(/(?<=\d) ?\[ ?[\d.,]+ ?(?:mm|in)?\]/gi);
  const text = inside ? inside.reduce((t, x) => t.replace(x, ""), both) : both.replace(/^\[ ?([^[\]]*?) ?\]$/, "$1");
  if (!/\d/.test(text) || text.length > 80) return null;
  if (strange(text)) {
    return /^[^A-Za-z]{2,20}$/.test(text) ? [{ kind: "length", about: null, text: null, value: null, tolerance: null, count: 1, others: [], hints: ["A letter of this text cannot be read."], sure: 0.1, signed: false }] : null;
  }
  const upper = text.toUpperCase();
  const bare = upper.replace(/^\d{1,3} ?[X×] ?(?=\S)/, "");
  if (THREAD.test(upper) && !(r.limits || r.pair)) return note("thread", text);
  if (CHAMFER.test(upper)) return note("other", text);
  if (/^[⌴⌵] ?Ø/.test(bare)) {
    const read = readRun({ ...r, text: upper.replace(/[⌴⌵] ?/, ""), after: undefined }, unit);
    if (read?.[0].kind === "diameter") read[0].hints.push(/⌴/.test(upper) ? "Of a counterbore." : "Of a countersink.");
    return read;
  }
  const depth = upper.match(DEPTH);
  if (depth && depth.index === 0) return note("depth", text);
  if (depth) {
    const hole = size(r, upper.slice(0, depth.index).replace(/ ?[X×]$/, ""), unit);
    return hole && [...hole, ...note("depth", text.slice(depth.index).trim())];
  }
  return size(r, upper, unit) ?? among(r, upper, unit);
}

// The number counts only when it stands at a line of the drawing (read.js); else the text is a note.
function among(r, text, unit) {
  const m = text.match(AMONG);
  if (!m || (!m.groups.before && !m.groups.words)) return null;
  const read = size(r, m.groups.size, unit);
  if (!read) return null;
  const words = [m.groups.before, m.groups.words].filter(Boolean).map((s) => s.trim()).join(" ... ");
  read[0].sure *= 0.75;
  read[0].hints.push(`Other words stand beside it: ${words}`);
  read[0].loose = true;
  return read;
}

// The unit that the words of a drawing name: "mm", "inch", or null when they name none or both.
export function unitOf(texts) {
  const all = texts.join("\n").toUpperCase();
  const says = (words) => new RegExp(String.raw`(?:DIM(?:ENSION)?S?\.?|UNITS?|LINEAR|SIZES)[^\n]{0,40}\b(?:${words})\b|^\(?(?:${words})\)?$|\b(?:ALL|IN) (?:${words})\b`, "m").test(all);
  const [mm, inch] = [says("MM|MILLIMET(?:ER|RE)S?") || /\bMILLIMET(?:ER|RE)S\b/.test(all), says("INCH(?:ES)?") || /\bINCHES\b/.test(all)];
  return mm === inch ? null : mm ? "mm" : "inch";
}

// A scale in words: {of, to, text}: `of` on the paper for `to` of the part. null: none, or not to scale.
export function scaleOf(text) {
  if (/\b(?:FULL SIZE|FULL SCALE)\b/i.test(text)) return { of: 1, to: 1, text: text.trim() };
  if (/\bHALF (?:SIZE|SCALE)\b/i.test(text)) return { of: 1, to: 2, text: text.trim() };
  const m = text.match(/^(?:.*\bSCALE\b ?[:=]? ?|\(?)(\d+(?:\.\d+)?) ?[:/] ?(\d+(?:\.\d+)?)\)?(?=$|[ ,;])/i);
  if (!m || !(Number(m[1]) > 0) || !(Number(m[2]) > 0)) return null;
  return { of: Number(m[1]), to: Number(m[2]), text: `${m[1]}:${m[2]}` };
}
