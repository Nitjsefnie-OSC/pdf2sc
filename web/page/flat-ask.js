// The words for a flat outline (#31): what each size is and how it is known, and the one question that is open, with its
// answers. Only words and which answers there are; what they do is in flat-page.js. Original code.

import { nameOf } from "./flat-file.js";
import { otherWords } from "./flat-next.js";
import { show } from "./flat-sum.js";
import { showTolerance } from "./values.js";

const SIGN = { diameter: "Ø", radius: "R" };
// How a size is known: a word for the list. Only what is open has a sign on the drawing (flat-draw.js).
export const HOW = { read: "Look at it", right: "Right", worked: "Worked out", unsure: "Not sure", missing: "Missing", person: "You said" };
const bare = (row, text) => `${SIGN[row.kind] && !/^\s*[Ø⌀R]/i.test(text) ? SIGN[row.kind] : ""}${text}`;
// A text such as 135° has its sign already.
export const withUnit = (row, text, unit) => `${bare(row, String(text).replace(/°$/, ""))}${row.kind === "angle" ? "°" : ` ${unit}`}`;
// All of a size: 4x Ø9 ±0.1 mm.
export function inFull(row, unit, text = row.text) {
  const { count = 1, tolerance = null } = row.size ?? {};
  const own = tolerance ? ` ${showTolerance(tolerance)}` : "";
  return `${count > 1 ? `${count}x ` : ""}${bare(row, String(text).replace(/°$/, ""))}${row.kind === "angle" ? "°" : ""}${own}${row.kind === "angle" ? "" : ` ${unit}`}`;
}
// What stays with a size when only another number is typed: said beside the field.
export const keeps = (row) => (row?.size?.tolerance ? `Its tolerance ${showTolerance(row.size.tolerance)} stays, unless you type another one behind the number. Type ±0 there for none.` : "");
export const called = (state, row) => (row.tie ? nameOf(state.shape, row.tie) : "a size that belongs to nothing yet");
const about = (row, unit) => `about ${withUnit(row, show(row.measured, 1), unit)}`;
const count = (n, one, many = `${one}s`) => `${n} ${n === 1 ? one : many}`;

// With one answer to these the missing places follow, so they are not called missing yet.
const ALIGNS = ["row", "same"];

// The one line over the list.
export function summary({ list, question }, out = 0) {
  const n = (...how) => list.filter((r) => how.includes(r.how)).length;
  const read = list.filter((r) => r.size?.readings.length).length;
  const look = n("read") + n("unsure");
  return [`${count(read, "size")} read from this picture.`, look ? `Look at ${look === read && look > 1 ? "each one" : look}.` : "You have looked at each one.", n("worked") ? `${n("worked")} more follow${n("worked") === 1 ? "s" : ""} from them.` : "", n("missing") && !ALIGNS.includes(question?.type) ? `${n("missing")} ${n("missing") === 1 ? "is" : "are"} missing.` : "", out ? `${out} left out.` : ""].filter(Boolean).join(" ");
}

// What is still missing before there is a part, in one sentence, or "".
export function lacks({ question, missing }, thickness) {
  const all = [missing && !ALIGNS.includes(question?.type) ? count(missing, "size") : question ? "your answer to the question above" : "", thickness ? "" : "the thickness"].filter(Boolean);
  return all.length ? `Still missing: ${all.join(" and ")}.` : "";
}

const WHAT = { x: "above each other", y: "side by side" };
const HAND = { say: "Mark by hand instead", do: "hand" };
const OUT = { say: "It is no size of this part", do: "out" };

// {text, pieces: the pieces of the picture, choices: [{say, do, value, text}], field: whether a number can be typed}.
// `do`: "agree" | "answer" | "out" | "thick" | "count" | "words" | "same" | "apart" | "odd" | "through" | "lines" | "loose" | "hand".
export function wordsOf(state, now) {
  const { question: q } = now;
  if (!q) return null;
  const { unit } = state;
  const { row } = q;
  const pieces = row?.size?.crop ? [row.size.crop] : [];
  const say = (text) => withUnit(row, text, unit);
  const all = (text = row.text) => inFull(row, unit, text);
  const seen = row?.size ? [...new Set(row.size.readings.filter((r) => r.seen).map((r) => r.text))] : [];
  const hints = row?.size?.hints.length ? ` ${row.size.hints.join(" ")}` : "";
  const ask = (text, choices, field = false) => ({ text, pieces, choices, field });
  switch (q.type) {
    case "place": {
      const thick = row.kind === "length" && row.size.readings[0]?.seen ? [{ say: "It is the thickness", do: "thick", text: row.size.readings[0].text }] : [];
      return ask(`Here stands ${row.size.said ? `"${row.size.said}"` : "a dimension line"}, and the page cannot tell what it measures. Is it a size of this outline?`, [...thick, OUT, HAND]);
    }
    case "look":
      return ask(`Is this ${all()}? It is hard to read. The other sizes say so: ${row.reason}.${hints}`, [{ say: `Yes, ${all()}`, do: "agree" }], true);
    case "line":
      return ask(`Is this ${all()}? ${seen.length && seen[0] !== row.text ? `The letters look like "${row.size.said}", but` : "It is hard to read, and"} its line is as long as ${say(row.text)}.${hints}`, [{ say: `Yes, ${all()}`, do: "agree" }], true);
    case "clash":
      return ask(`${seen.length ? `This reads ${seen.map(say).join(" or ")}` : "This is hard to read"}, but the other sizes give ${say(row.text)} (${row.reason}). Which one is right?${hints}`, [...seen.filter((text) => text !== row.text).map((text) => ({ say: say(text), do: "answer", value: row.size.readings.find((r) => r.text === text).value, text })), { say: `${say(row.text)}, as the others say`, do: "agree" }], true);
    case "type":
      return ask(seen.length ? `This reads ${seen.map(say).join(" or ")}, but its line measures ${about(row, unit)}. What does it say?${hints}` : `What does this number say? Its line measures ${about(row, unit)}.`, [...seen.map((text) => ({ say: `${say(text)} is right`, do: "answer", value: row.size.readings.find((r) => r.text === text).value, text })), OUT], true);
    case "sum": {
      const other = q.value === null ? [] : [{ say: `${say(q.value)} is right`, do: "answer", value: q.value, text: show(q.value, 4) }];
      return ask(q.value === null ? `These sizes do not add up: ${q.reason}. Is this one, ${say(row.text)}, right?` : `These sizes do not add up. Here stands ${say(row.text)}, but the others give ${say(q.value)} (${q.reason}). Which one is right?`, [{ say: `${say(row.text)} is right`, do: "agree" }, ...other], true);
    }
    case "each":
      return ask(`Is this ${all()}? Compare each digit with the picture.${hints}`, [{ say: "Yes, this is right", do: "agree" }, OUT], true);
    case "twice":
      return ask(`Two sizes stand at this hole. Does ${all()} belong to it?`, [{ say: "No, leave this one out", do: "out" }, HAND]);
    case "words":
      return ask(`Beside this hole stands "${otherWords(row.size)}". The page and the plugin only make plain round holes that go through. Does it change the shape of the hole?`, [HAND, { say: "No, it is a plain hole", do: "words" }]);
    case "count": {
      if (row.tie.round === undefined) return ask(`This says ${row.size.count} times. The page takes it for one place only, and asks for the others.`, [{ say: "All right, for this place", do: "count", value: 1 }, HAND]);
      return ask(`This says ${row.size.count} times, but the page sees ${count(q.there, "hole")} of this size in the picture. How many are there?`, [{ say: `${q.there}, as in the picture`, do: "count", value: q.there }, HAND]);
    }
    case "bare": {
      const like = q.like && q.like.value !== null ? [{ say: `${withUnit(q.like, q.like.text, unit)} is for all ${q.all}`, do: "count", id: q.like.id, value: q.all }] : [];
      return ask(`Here is a hole without a size of its own. How large is it across? In the picture it measures ${about(row, unit)}.`, like, true);
    }
    case "missing":
      return ask(`The ${called(state, row)} is missing: ${row.size ? "its number cannot be read" : "no size on the drawing gives it"}, and it does not follow from the others. How ${row.kind === "angle" ? "large" : "long"} is it? In the picture it measures ${about(row, unit)}.`, row.size ? [OUT] : [], true);
    case "same": {
      const { axis, a, b } = q.pairs[0];
      const hole = [a, b].some((l) => state.shape.levels[axis].slice(state.shape.n).includes(l));
      return ask(`Do ${hole ? "this hole and this edge" : "these two edges"} lie in one line? They do in the picture, but no size says it.`, [{ say: "Yes, in one line", do: "same" }, { say: "No", do: "apart" }]);
    }
    case "row":
      return ask(`Do these holes stand in line, exactly ${[...new Set(q.pairs.map(({ axis }) => WHAT[axis]))].join(" and ")}? They do in the picture, but no size says it.`, [{ say: "Yes, in line", do: "same" }, { say: "No", do: "apart" }]);
    case "crossed":
      return ask("With these sizes the edges of the part would cross each other. One of them is wrong. Press it in the list and correct it.", [HAND]);
    case "room":
      return ask("With these sizes a hole would run into an edge or into another hole. One of them is wrong. Press it in the list and correct it.", [HAND]);
    case "unlike":
      return ask("With these sizes the part looks different from the picture. Compare the list with the drawing: is a size wrong? Some drawings are not drawn to scale; then all can be right.", [{ say: "All sizes are right", do: "odd" }]);
    case "through": {
      const one = q.rows.length === 1 && (now.cover.of.get(q.rows[0].id)?.length ?? 1) === 1;
      return ask(`${one ? "Does this hole" : `Do these holes (${q.rows.map((r) => inFull(r, unit)).join(", ")})`} go through the whole part? The drawing does not say it.`, [{ say: one ? "Yes, it goes through" : "Yes, all go through", do: "through" }, { say: "No", do: "blind" }]);
    }
    case "lines":
      return ask("Inside the outline something is drawn that belongs to no size: a step, a pocket, a bend or a very small hole can look like this. The page makes only a flat plate with holes. Is the part flat there?", [{ say: "Yes, it is flat there", do: "lines" }, { say: "No", do: "blind" }]);
    case "loose": {
      const texts = q.loose.filter((t) => t.text !== "?").map((t) => `"${t.text.slice(0, 40)}"`);
      const unread = q.loose.length - texts.length;
      const what = [...texts.slice(0, 8), texts.length > 8 ? `${texts.length - 8} more` : "", unread ? `${count(unread, "place")} that cannot be read` : ""].filter(Boolean).join(", ");
      return { text: `This is in no size of the list: ${what}. Does it change the part, such as a thread, a bend or a chamfer? If it says how thick the part is, type that below.`, pieces: q.loose.slice(0, 6).map((t) => t.crop), choices: [{ say: "No, go on without it", do: "loose" }, HAND], field: false };
    }
    default:
      return ask(`These sizes do not fit together${q.rows?.length ? `: ${q.rows.map((r) => withUnit(r, r.text, unit)).join(", ")}` : ""}. Press the wrong one in the list and correct it.`, [HAND]);
  }
}
export const BLIND = "Then this page cannot make the part: from one view it only makes flat plates with holes that go through. Mark the sizes by hand and draw the part with them.";
