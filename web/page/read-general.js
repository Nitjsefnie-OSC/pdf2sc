// The general tolerance of a drawing (#56): what holds for all sizes without one of their own. A text is taken as a
// whole or not at all: one word that is not known here, and the page asks. How such notes are written: the sources in
// docs/decisions/56-general-tolerance.md. Original code.

import { middle } from "./read-texts.js";
import { tidy } from "./read-words.js";
import { parseTolerance } from "./values.js";

const N = String.raw`(?:(?:\d+ )?\d+ ?\/ ?\d+|\d+[.,]\d+|\d+|[.,]\d+)`;
const VALUE = new RegExp(String.raw`(?<value>± ?${N}|\+ ?${N} ?\/? ?- ?${N}|- ?${N} ?\/? ?\+ ?${N})(?<unit> ?(?:°|DEG(?:REES?)?\b\.?|MM\b|INCH(?:ES)?\b|IN\b\.?|"|'))?(?: ?(?<minutes>\d{1,2}) ?')?`, "iy");
// ISO 2768 (machined, sheet metal) and ISO 13920 (welded), with the class behind the name: ISO 2768-mK, ISO 13920-BE.
const STANDARD = /(?:DIN ?)?(?:EN ?)?ISO ?(2768|13920)(?: ?- ?([12])(?!\d))?(?: ?: ?(?:19|20)\d\d)?(?: ?[- ] ?([A-Z]{1,2}))?(?![A-Z\d])/iy;
const CLASSES = { 2768: /^[fmcv][HKL]?$/i, 13920: /^[A-D][E-H]?$/i };
// How a drawing is to be read: no tolerance stands in it.
const RULES = /(?:(?:ASME|ANSI) ?Y ?14\.\d+(?: ?M)?(?: ?- ?(?:19|20)\d\d)?|(?:DIN ?)?(?:EN ?)?ISO ?(?:8015|1101)(?: ?: ?(?:19|20)\d\d)?)(?![A-Z\d])/iy;
const WORDY = /(ONE|TWO|THREE|FOUR|[1-4])[ -]?(?:PLACES?|PLCS?\b\.?|PL\b\.?)(?:[ -]?(?:DECIMALS?|DEC\b\.?))?(?![A-Z])/iy;
const DOTTED = /(?:X{1,3}|0|#)?[.,](X{1,5}|0{1,5}|#{1,5})(?![\dX#])( ?°)?/iy;
const WHOLE = /X[.,]?( ?°)?(?![A-Z\d.,])/iy;
const WORD = /[A-ZÄÖÜß]+/iy;
const SKIP = /(?:[\s:;=()/|*&-]|[.,](?![X\d#]))+/iy; // not the point of .XX
const COUNT = { ONE: 1, TWO: 2, THREE: 3, FOUR: 4 };
const SUBJECTS = [
  ["fraction", /^FRAC(?:TION(?:S|AL)?|S)?$/],
  ["decimals", /^DEC(?:IMALS?)?$/],
  ["angle", /^(?:ANG(?:LES?|ULAR)?|WINKEL(?:MA(?:SS|ß)E)?)$/i],
  ["all", /^(?:LINEAR|LENGTHS?|LÄNGEN(?:MA(?:SS|ß)E)?)$/i],
];
const SPEAKS = /^(?:TOLERANCES?|TOLS?|(?:ALLGEMEIN|FREIMA(?:SS|ß))?TOLERANZ(?:EN)?)$/i;
const UNLESS = /^(?:UNLESS|OTHERWISE|IF|WENN|SOFERN|FALLS|OHNE)$/;
const FILLER = new Set(("SPECIFIED NOTED STATED GIVEN SHOWN INDICATED NOT WHERE ALL GENERAL STANDARD ON FOR OF ARE IS TO BE AS FOLLOWS FOLLOWING THE AND "
  + "DIMENSIONS DIMENSION DIMS DIM SIZES IN INCHES INCH MM MILLIMETERS MILLIMETRES UNTOLERANCED WITHOUT PER ACC ACCORDING APPLY INTERPRET "
  + "DIMENSIONING TOLERANCING DRAWING DEGREES NACH FÜR ALLE MASSE NICHT ANDERS ANGEGEBEN TOLERANZANGABE TOLERIERTE TOLERIERUNG ANGABEN IST SIND").split(" "));
const UNITS = { MM: "mm", MILLIMETERS: "mm", MILLIMETRES: "mm", INCH: "inch", INCHES: "inch" };
const LONG = 500; // letters of the text in the file (docs/format.md)
const MOST = 12; // values in it

const each = (t, f) => t && { upper: f(t.upper), lower: f(t.lower) };

// The two limits of a value; ±30' and ±0° 30' in degrees. null when it cannot be read.
function limits({ value, unit = "", minutes }, angle) {
  const { tolerance = null } = parseTolerance(value);
  if (/'/.test(unit)) return angle && !minutes ? each(tolerance, (n) => n / 60) : null;
  if (!minutes || !tolerance) return tolerance;
  return angle && /^± ?\d+$/.test(value) && Number(minutes) < 60 ? { upper: tolerance.upper + minutes / 60, lower: tolerance.lower - minutes / 60 } : null;
}

// What one text says. `rules`: {for, places, upper, lower}; `label`: what it names without a value behind it; `free`: a value
// that belongs to nothing in this text; `unknown`: what is not known here. `open`: the text as a whole speaks of tolerances.
export function statement(given, open = false) {
  const text = tidy(given).replace(/^\d{1,2}[.)] /, "").slice(0, LONG);
  const out = { rules: [], standard: null, label: null, free: null, speaks: open, unless: false, reads: false, unknown: [], units: new Set() };
  let at = 0;
  let subject = null;
  const take = (pattern) => {
    pattern.lastIndex = at;
    const m = pattern.exec(text);
    if (m) at = pattern.lastIndex;
    return m;
  };
  const name = (what, places = null) => {
    // DECIMALS .XX and LINEAR .XX are one name; DECIMALS AND FRACTIONS are two for one value.
    if (subject && !(what === "decimals" && ["decimals", "all"].includes(subject.for) && subject.places === null)) out.unknown.push("two names for one value");
    subject = { for: what, places };
  };
  const value = (m) => {
    const own = (m.groups.unit ?? "").toUpperCase();
    const turned = /°|DEG|'/.test(own);
    const what = subject ?? { for: turned ? "angle" : "all", places: null };
    const angle = what.for === "angle";
    const length = /MM|IN|"/.test(own);
    if (length) out.units.add(/MM/.test(own) ? "mm" : "inch");
    const tolerance = limits(m.groups, angle);
    if (!tolerance || (turned && !angle) || (length && angle)) out.unknown.push(m[0]);
    else if (subject || out.speaks || out.unless) out.rules.push({ ...what, ...tolerance });
    else if (out.free) out.unknown.push(m[0]);
    else out.free = { ...tolerance, turned };
    subject = null;
  };
  const standard = ([all, number, part, kind]) => {
    if ((kind && !CLASSES[number].test(kind)) || out.standard || part === "2") return out.unknown.push(all);
    const written = kind && (number === "2768" ? kind[0].toLowerCase() + kind.slice(1).toUpperCase() : kind.toUpperCase());
    out.standard = `ISO ${number}${written ? `-${written}` : ""}`;
    return undefined;
  };
  const word = ([said]) => {
    const upper = said.toUpperCase();
    const known = SUBJECTS.find(([, test]) => test.test(upper));
    if (known) name(known[0]);
    else if (SPEAKS.test(upper)) out.speaks = true;
    else if (UNLESS.test(upper)) out.unless = true;
    else if (!FILLER.has(upper)) out.unknown.push(said);
    if (UNITS[upper]) out.units.add(UNITS[upper]);
  };
  while (at < text.length) {
    let m;
    if ((m = take(VALUE))) value(m);
    else if ((m = take(STANDARD))) standard(m);
    else if (take(RULES)) out.reads = true;
    else if ((m = take(WORDY))) name("decimals", COUNT[m[1].toUpperCase()] ?? Number(m[1]));
    else if ((m = take(DOTTED))) name(m[2] ? "angle" : "decimals", m[2] ? null : m[1].length);
    else if (take(SKIP)) continue;
    else if ((m = take(WHOLE))) name(m[1] ? "angle" : "decimals", m[1] ? null : 0);
    else if ((m = take(WORD))) word(m);
    else {
      const [other] = text.slice(at).match(/^\S+/);
      out.unknown.push(other);
      at += other.length;
    }
  }
  // The words can also stand behind the value: ±0.2 IF NOT GIVEN.
  if (out.free && (out.speaks || out.unless)) {
    const { turned, ...tolerance } = out.free;
    out.rules.push({ for: turned ? "angle" : "all", places: null, ...tolerance });
    out.free = null;
  }
  if (subject && (out.rules.length || out.free || out.standard)) out.unknown.push("a name without a value");
  else if (subject) out.label = subject;
  else if (out.speaks && !out.rules.length && !out.standard && !out.reads) out.label = { for: "all", places: null };
  return out;
}

// Each rule once; null when two of them do not say the same.
function merged(rules) {
  const by = new Map();
  for (const r of rules) {
    const key = `${r.for} ${r.places}`;
    const old = by.get(key);
    if (old && (old.upper !== r.upper || old.lower !== r.lower)) return null;
    by.set(key, r);
  }
  return [...by.values()];
}
const nothing = (r) => !r.upper && !r.lower;

const HOW = "Type it as ±0.2, or .XX ±.01 .XXX ±.005, or ISO 2768-m.";
// What a person types, as it stands on a drawing: {rules, standard} or {error}.
export function typed(text, unit) {
  const s = statement(text, true);
  const rules = merged(s.rules);
  if (s.unknown.length) return { error: `This is not understood: ${s.unknown[0].slice(0, 40)}. ${HOW}` };
  if (!rules) return { error: "Two values are given for the same sizes." };
  if (rules.length && s.standard) return { error: "Type the values or the standard, not both." };
  if (!rules.length && !s.standard) return { error: HOW };
  if (rules.length > MOST) return { error: `At most ${MOST} values.` };
  if (rules.some(nothing)) return { error: "A tolerance of 0 is none." };
  if ([...s.units].some((u) => u !== unit)) return { error: `The drawing is set to ${unit === "mm" ? "millimeters" : "inches"}, and this names another unit.` };
  return { rules, standard: s.standard };
}

const HEAD = /^(?:REV(?:ISIONS?)?\.?|LTR\.?|ZONE|DESCRIPTION|DATE|APPROVED|APPR?D?\.?|BY|EC[NO]\.?|CHANGES?|ÄNDERUNG(?:EN)?|DATUM|NAME|INDEX|ZUST\.?)$/i;
const CHANGE = /^(?:REV|LTR|ZONE|CHANGE|EC[NO]|ÄNDERUNG|INDEX|ZUST)/i;
export const DATE = /^\d{1,4}[-./]\d{1,2}[-./]\d{1,4}$|^\d{1,2}[ -]?[A-ZÄ]{3,9}\.?[ ,-]*\d{2,4}$/i;

// Tells of a text whether it stands in a row of the list of changes: its row has a date or the letter of a change, and a
// head row of such a list reaches over it.
export function changesOf(runs) {
  const rows = [];
  for (const r of runs.filter((o) => HEAD.test(tidy(o.text))).slice(0, 400)) {
    const row = rows.find(([o]) => Math.abs(o.y - r.y) < 0.6 * o.size);
    if (row) row.push(r);
    else rows.push([r]);
  }
  const heads = rows.filter((row) => row.length >= 3 && row.some((r) => CHANGE.test(tidy(r.text))));
  const marks = heads.length ? runs.filter((r) => DATE.test(tidy(r.text)) || /^(?:[A-Z]|\d{1,2})$/i.test(tidy(r.text))) : [];
  const over = (row, r) => {
    const x = (r.x0 + r.x1) / 2;
    return x > Math.min(...row.map((o) => o.x0)) - 2 * r.size && x < Math.max(...row.map((o) => o.x1)) + 6 * r.size;
  };
  return (r) => heads.some((row) => !row.includes(r) && over(row, r)) && marks.some((o) => o !== r && Math.abs(o.y - r.y) < 0.6 * r.size);
}

const same = (a, b) => a.along[0] * b.along[0] + a.along[1] * b.along[1] > 0.999;

// The names that a value can belong to: the text on its row to the left, or what stands right above it. When the text on its
// left is no known name (HOLES ±.002 below TOLERANCES) it has none.
function namesOf(v, labels, runs) {
  const row = (r) => r !== v && same(r, v) && Math.abs(r.y - v.y) < 0.5 * v.size;
  const beside = runs.filter((r) => row(r) && r.x1 < v.x0 + 0.2 * v.size && v.x0 - r.x1 < 15 * v.size).sort((a, b) => b.x1 - a.x1)[0];
  const left = labels.filter(({ r }) => r === beside);
  if (beside && !left.length) return [];
  const above = labels.filter(({ r }) => same(r, v) && r.y - v.y > 0.7 * v.size && r.y - v.y < 2.6 * v.size && r.x0 < v.x1 && r.x1 > v.x0);
  return [...left, ...above];
}

// Words that go on in the next line, or stand close beside, can say that it holds for something else: ON HOLES ONLY.
const ON = /^\(?(?:ON|FOR|OF|AT|TO|FROM|ONLY|BETWEEN|EXCEPT|FÜR|AN|BEI|NUR|AUSSER)\b/i;
const goesOn = (r, runs) => runs.some((o) => o !== r && same(o, r) && o.x0 < r.x1 + 2 * r.size && o.x1 > r.x0 - 2 * r.size
  && r.y - o.y > -0.5 * r.size && r.y - o.y < 2.2 * r.size && ON.test(tidy(o.text)) && statement(o.text).unknown.length > 0);

// TOLERANCE ±.002 below HOLE POSITIONS can belong to that line. Not when it says itself that it is general.
const under = (r, s, runs) => !s.unless && !s.standard && !placed(s) && !/GENERAL|ALLGEMEIN|FREIMA/i.test(r.text)
  && runs.some((o) => o !== r && same(o, r) && o.x0 < r.x1 && o.x1 > r.x0 && o.y - r.y > 0.7 * r.size && o.y - r.y < 2.6 * r.size && statement(o.text).unknown.length > 0);

// These are never asked: their numbers belong to a frame, a surface, a scale or a size.
const NEVER = new Set(["frame", "finish", "letter", "joined", "second", "strange", "scale"]);
const placed = (s) => s.rules.some((x) => x.for === "decimals" && x.places !== null);
const strong = (s) => Boolean(s.speaks || s.unless || s.standard || placed(s));

// Sorts the texts: {used, weak, labels, frees}, and tells `doubt` which ones it cannot take.
function sorted(list, runs, title, changed, doubt) {
  const out = { used: [], weak: [], labels: [], frees: [] };
  for (const { r, s } of list) {
    const says = s.rules.length > 0 || Boolean(s.standard);
    if ((says || s.free) && changed(r)) doubt(r, "changes");
    else if (s.unknown.length) {
      // UNLESS OTHERWISE SPECIFIED, FINISH 125 says nothing about tolerances; HOLE TOLERANCE ±.002 does.
      if (s.standard || (s.speaks && /\d/.test(r.text)) || placed(s) || (s.unless && s.rules.length && s.unknown.length < 3)) doubt(r, "words");
    } else if ((says || s.free) && goesOn(r, runs)) doubt(r, "words");
    else if (says && !title(r) && under(r, s, runs)) doubt(r, "alone");
    else if (says) out[strong(s) ? "used" : "weak"].push({ r, s });
    else if (s.free) out.frees.push({ r, s });
    else if (s.label) out.labels.push({ r, s });
  }
  return out;
}

// The general tolerance of the sheet: {state, text, rules, standard, unit, place, doubts: [{text, why}]}. Only with the state
// "read" it is filled in; with "doubt" the page shows the texts and asks. `others`: the texts that are no sizes, with their
// reason (read-sheet.js), so no size at a line of its own is ever asked here. `units`: those that the drawing names.
export function generalOf(runs, others, units) {
  const doubts = [];
  const doubt = (r, why) => doubts.push({ text: tidy(r.text).slice(0, 120), why });
  const list = runs.filter((r) => others.has(r) && !NEVER.has(others.get(r)) && (!r.frame || others.get(r) === "title") && r.text.length < LONG)
    .map((r) => ({ r, s: statement(r.text) }));
  const { used, weak, labels, frees } = sorted(list, runs, (r) => others.get(r) === "title", list.some(({ s }) => strong(s)) ? changesOf(runs) : () => false, doubt);
  for (const v of frees.slice(0, 200)) {
    const found = namesOf(v.r, labels.slice(0, 200), runs);
    const label = found[0]?.s.label;
    const what = label?.for === "all" && v.s.free.turned ? { for: "angle", places: null } : label;
    const { upper, lower, turned } = v.s.free;
    if (found.length === 1 && (what.for === "angle" || !turned)) used.push({ r: v.r, name: found[0].r, s: { ...v.s, rules: [{ ...what, upper, lower }], speaks: found[0].s.speaks } });
    else if (found.length || others.get(v.r) === "title") doubt(v.r, "alone");
  }
  // ANGLES ±1° alone can speak of one place; near other words about tolerances it is general.
  const anchors = [...used, ...labels, ...list].filter(({ s }) => strong(s)).map(({ r }) => r);
  const near = (r) => anchors.some((o) => Math.hypot(...middle(o).map((c, i) => c - middle(r)[i])) < 25 * r.size);
  const sure = [...used, ...weak].filter(({ r }) => near(r));
  for (const { r } of used.filter((u) => !sure.includes(u))) doubt(r, "alone");
  const none = { text: "", rules: [], standard: null, unit: null, place: null };
  if (!sure.length) {
    if (!doubts.length) for (const { r, s } of labels) if (s.speaks) doubt(r, "empty");
    return { state: doubts.length ? "doubt" : "none", ...none, doubts: doubts.slice(0, 6) };
  }
  const rules = merged(sure.flatMap(({ s }) => s.rules));
  const standards = [...new Set(sure.map(({ s }) => s.standard).filter(Boolean))];
  const named = [...new Set(sure.flatMap(({ s }) => [...s.units]))];
  const text = [...new Set(sure.map(({ r, name }) => [name && tidy(name.text), tidy(r.text)].filter(Boolean).join(" ")))].join("; ").slice(0, LONG);
  const whole = (why) => doubts.push({ text: text.slice(0, 120), why });
  const clear = rules && rules.length <= MOST && standards.length < 2 && !(standards.length && rules.length) && !rules.some(nothing);
  if (!clear) whole("two");
  if (new Set([...units, ...named]).size > 1) whole("unit");
  const place = sure.every(({ r }) => others.get(r) === "title") ? "in the title block" : "on the drawing";
  return { ...none, state: doubts.length ? "doubt" : "read", text, ...(clear && { rules, standard: standards[0] ?? null }), unit: named[0] ?? null, place, doubts: doubts.slice(0, 6) };
}
