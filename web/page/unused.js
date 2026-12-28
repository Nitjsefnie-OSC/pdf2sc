// What stands on the sheet and is in no size, for beside the button of the part (#189): who gets a part without a word about it
// thinks that the drawing says no more. Captions, names and zones are left away. The same rule as in asides.rs and idle.rs of reader/src/sizes,
// for what the page's own reader finds; it goes when that library reads for the page (#167). Original code.

import { WHY } from "./general.js";
import { readable, tidy } from "./read-words.js";

const LONG = 120; // letters of one text
const NAME = String.raw`(?:[A-Z]\. ?){1,3}[A-Z]+`;
const YEAR = String.raw`(?:[A-Z.]+ ){1,4}(?:19|20)\d\d`;
// They say nothing about the shape. What has another word or number stays: better one text too many than a lost one.
const IDLE = [
  /^(?:SECTION|VIEW|DETAIL|SCHNITT|ANSICHT|EINZELHEIT) [A-Z]{1,2}(?: ?- ?[A-Z]{1,2})?$/i,
  new RegExp(String.raw`^(?:DRAWN|DRN|CHECKED|CHKD|APPROVED|DESIGNED) BY:?(?: ${NAME})?$`, "i"),
  new RegExp(String.raw`^(?:DRAWN|DRN|DESIGNED) BY:? ${YEAR}$`, "i"),
  /^(?:NOTES? ?:?|REVISIONS?|REVISION HISTORY|REV\.?|DESCRIPTION|DATE|APPROVED|[A-Z][.)])$/i,
  /^(?:ALL )?DIMENSIONS?(?: ARE)? IN (?:MM|MILLIMET(?:ER|RE)S?|INCH(?:ES)?)\.?$/i,
];
const BY = new RegExp(String.raw`^BY:? (?:${NAME}|${YEAR})$`, "i"); // only in the title block: a note can go on with BY
const OF_SHEET = /^\d{4}[-./]\d{1,2}[-./]\d{1,2}$|^\d{1,2}[-./]\d{1,2}[-./]\d{4}$|^(?:(?:SHEET|PAGE|BLATT):? ?)?\d{1,3} (?:OF|VON) \d{1,3}$/i;
const SCALE = /\d+(?:\.\d+)? ?[:/] ?\d+(?:\.\d+)?|\b(?:FULL|HALF) (?:SIZE|SCALE)\b/i;
const HEAD = /^UNLESS OTHERWISE (?:SPECIFIED|NOTED|STATED) ?:?$/i; // of the general tolerance
const WHAT = { frame: "a tolerance frame", finish: "a surface sign", flag: "the number of a note", table: "in a table", letter: "in a circle" };
// The most important ones first.
const ORDER = ["tolerance", "note", "strange", "zone", "frame", "finish", "flag", "letter", "table", "title"];

const words = (text) => text.split(" ").length;
// STEEL, 12 THICK is a material and says more.
const saysMore = (text) => /[°Ø]/.test(text) || (/\d/.test(text) && words(text) > 2);

// Is it the value of a field of the title block, alone or behind its label: REV 3?
const isField = (text, title) => Object.values(title ?? {}).some(({ text: value }) => value && !saysMore(value) && text.endsWith(value) && !/\d/.test(text.slice(0, -value.length)));

function inTitle(text, { title, scale }) {
  if (OF_SHEET.test(text) || BY.test(text) || isField(text, title)) return false;
  const rest = scale.said ? text.replace(SCALE, " ").trim() : text; // what stands beside the scale is looked at alone
  return /\d/.test(rest) || words(rest) > 2;
}

function counts({ why, text }, result) {
  if (!text || !ORDER.includes(why) || IDLE.some((test) => test.test(text))) return false;
  const { general } = result;
  if (general?.state === "read" && (HEAD.test(text) || tidy(general.text).split("; ").some((t) => t === text || (why === "title" && t.endsWith(text))))) return false;
  if (why === "zone") return text.length > 2;
  if (why === "letter") return /^\d+$/.test(text) && Number(text) > (result.plan ?? 0);
  return why !== "title" || inTitle(text, result);
}

const shown = (text) => readable(text.length > LONG ? `${text.slice(0, LONG)}...` : text);

// `result`: what the page read (read.js). Returns the sentences for the person, each once.
export function unused(result) {
  if (result?.state !== "read") return [];
  const { general, scale, lost = [] } = result;
  const open = general?.state === "doubt" ? general.doubts : [];
  const texts = result.others.map(({ why, text }) => ({ why, text: tidy(text).trim() })).filter((o) => counts(o, result) && !open.some(({ text }) => tidy(text).endsWith(o.text)));
  texts.sort((a, b) => ORDER.indexOf(a.why) - ORDER.indexOf(b.why));
  return [...new Set([
    ...open.map(({ text, why }) => `General tolerance "${shown(text)}": ${WHY[why]}`),
    ...(scale.state === "differ" ? [`The title block says ${scale.said.text}, but the lengths of the drawing say another scale`] : []),
    ...lost,
    ...texts.map(({ why, text }) => `"${shown(text)}"${WHAT[why] ? ` (${WHAT[why]})` : ""}`),
  ])];
}

// For beside the question how thick the part is. `texts` speak of it: THK 12, 12 THICK, T = 12. `material`: each one with a number,
// since 12 PLATE says it too, and an S235 too much does no harm there.
export function ofThickness(result) {
  const texts = (result?.others ?? []).map(({ text }) => tidy(text).trim()).filter((t) => /\d/.test(t) && /THICK|THK|(?:^|[^A-Z])T ?= ?\d/i.test(t));
  const { text, others = [] } = result?.title?.material ?? {};
  const material = [text, ...others].filter((m) => m && /\d/.test(m) && !texts.some((t) => t.includes(m)));
  return { texts: [...new Set(texts.map(shown))], material: [...new Set(material.map(shown))] };
}
