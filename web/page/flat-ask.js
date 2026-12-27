// The words for a flat outline (#31): what each size is and how it is known, and the one question that is open, with its
// answers. Only words and which answers there are; what they do is in flat-page.js. Original code.

import { nameOf } from "./flat-file.js";
import { show } from "./flat-sum.js";

export const HOW = { read: "Read", worked: "Worked out", unsure: "Not sure", missing: "Missing", person: "You said" };
export const unitOf = (row, unit) => (row.kind === "angle" ? "°" : ` ${unit}`);
// A text such as 135° has its sign already.
export const withUnit = (row, text, unit) => `${String(text).replace(/°$/, "")}${unitOf(row, unit)}`;
export const called = (state, row) => (row.tie ? nameOf(state.shape, row.tie) : "a line that belongs to nothing yet");
const about = (row, unit) => `about ${withUnit(row, show(row.measured, 1), unit)}`;

const count = (n, one, many) => `${n} ${n === 1 ? one : many}`;

// "10 read, 2 worked out, 1 not sure".
export function summary(list) {
  const n = (how) => list.filter((r) => r.how === how).length;
  return [["read", "read"], ["worked", "worked out"], ["person", "said by you"], ["unsure", "not sure"], ["missing", "missing"]].filter(([how]) => n(how)).map(([how, words]) => `${n(how)} ${words}`).join(", ");
}

// What is still missing before there is a part, in one sentence, or "".
export function lacks({ question, missing }, thickness) {
  const all = [missing ? count(missing, "size", "sizes") : question ? "the answer to the question above" : "", thickness ? "" : "the thickness"].filter(Boolean);
  return all.length ? `Still missing: ${all.join(" and ")}.` : "";
}

// {text, piece: the piece of the picture, choices: [{say, do, value, text}], field: whether a number can be typed}.
// `do`: "agree" | "answer" | "out" | "same" | "apart" | "odd" | "hand".
export function wordsOf(state, now) {
  const { question: q } = now;
  if (!q) return null;
  const { unit } = state;
  const { row } = q;
  const piece = row?.size?.crop ?? q.loose?.crop ?? null;
  const HAND = { say: "Mark by hand instead", do: "hand" };
  const out = { say: "It is no size of this part", do: "out" };
  const name = row && called(state, row);
  const say = (text) => withUnit(row, text, unit);
  switch (q.type) {
    case "place":
      return { text: `Here is a dimension line${row.size.said ? ` with "${row.size.said}"` : ""}, and the page cannot tell which edge it measures. Is it a size of this part?`, piece, choices: [out, HAND], field: false };
    case "look":
      return { text: `Is this ${say(row.text)}? It is hard to read. The other sizes say so: ${row.reason}.`, piece, choices: [{ say: `Yes, ${say(row.text)}`, do: "agree" }], field: true };
    case "line": {
      const said = row.size.said && row.size.said !== row.text ? `The letters look like "${row.size.said}", but` : "It is hard to read, and";
      return { text: `Is this ${say(row.text)}? ${said} its line is as long as ${say(row.text)}.`, piece, choices: [{ say: `Yes, ${say(row.text)}`, do: "agree" }], field: true };
    }
    case "clash": {
      const seen = [...new Set(row.size.readings.filter((r) => r.seen).map((r) => r.text))].slice(0, 2);
      const read = seen.length ? `This reads ${seen.map(say).join(" or ")}` : "This is hard to read";
      return { text: `${read}, but the other sizes give ${say(row.text)} (${row.reason}). Which one is right?`, piece, choices: [...seen.filter((text) => text !== row.text).map((text) => ({ say: say(text), do: "answer", value: parseFloat(text), text })), { say: `${say(row.text)}, as the others say`, do: "agree" }], field: true };
    }
    case "type": {
      const seen = [...new Set(row.size.readings.filter((r) => r.seen).map((r) => r.text))].slice(0, 2);
      return { text: seen.length ? `This reads ${seen.map(say).join(" or ")}, but its line measures ${about(row, unit)}. What does it say?` : `What does this number say? Its line measures ${about(row, unit)}.`, piece, choices: [...seen.map((text) => ({ say: `${say(text)} is right`, do: "answer", value: parseFloat(text), text })), out], field: true };
    }
    case "sum": {
      const other = q.value === null ? [] : [{ say: `${say(q.value)} is right`, do: "answer", value: q.value, text: show(q.value, 4) }];
      return { text: q.value === null ? `These sizes do not add up: ${q.reason}. Is this one, ${say(row.text)}, right?` : `These sizes do not add up. Here stands ${say(row.text)}, but the others give ${say(q.value)} (${q.reason}). Which one is right?`, piece, choices: [{ say: `${say(row.text)} is right`, do: "agree" }, ...other], field: true };
    }
    case "missing":
      return { text: `The ${name} is missing: ${row.size ? "its number cannot be read" : "no size on the drawing gives it"}, and it does not follow from the others. How ${row.kind === "angle" ? "large" : "long"} is it? In the picture it measures ${about(row, unit)}.`, piece, choices: row.size ? [out] : [], field: true };
    case "same":
      return { text: "Do these two edges lie in one line? They do in the picture, but no size says it.", piece: null, choices: [{ say: "Yes, in one line", do: "same" }, { say: "No", do: "apart" }], field: false };
    case "crossed":
      return { text: "With these sizes the edges of the part would cross each other. One of them is wrong. Press it in the list and correct it.", piece: null, choices: [HAND], field: false };
    case "unlike":
      return { text: "With these sizes the part looks different from the picture. Compare the list with the drawing: is a size wrong? Some drawings are not drawn to scale; then all can be right.", piece: null, choices: [{ say: "All sizes are right", do: "odd" }], field: false };
    case "loose":
      return { text: q.loose.arrow ? "Here is an arrow that belongs to no size in the list. Is there a size of this part here? Then mark the sizes by hand. If not, go on." : `Here stands ${q.loose.number ? `"${q.loose.number}"` : "something"} that belongs to no size in the list. The other sizes are enough without it. Is it a size of this part that has to be there?`, piece, choices: [{ say: "Go on without it", do: "out" }, HAND], field: false };
    default:
      return { text: `These sizes do not fit together${q.rows?.length ? `: ${q.rows.map((r) => withUnit(r, r.text, unit)).join(", ")}` : ""}. Press the wrong one in the list and correct it.`, piece: null, choices: [HAND], field: false };
  }
}
