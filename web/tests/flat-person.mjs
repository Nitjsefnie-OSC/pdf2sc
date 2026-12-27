// Plays the person at the list of sizes of a flat outline (#31): answers each question with what the drawing means, counts
// the answers, and looks for a value that is wrong and that nobody asked about. Original code.

import { nextOf } from "../page/flat-next.js";
import { agree, answer, begin, inOneLine, leaveOut, setCount, setWords, settle } from "../page/flat-state.js";
import { measureOf, pixelsOf } from "../page/flat-solve.js";

// What a tie measures on the true part, whose corners and holes are in mm, y down, in the order of the outline.
function trueOf(shape, { tie, kind }, places, holes, k) {
  if (tie.round !== undefined) return measureOf(kind, 2 * holes[tie.round].radius);
  if (tie.axis) {
    // A level: any corner or hole that lies on it.
    const at = (level) => places[shape.levels[tie.axis].indexOf(level)][tie.axis === "x" ? 0 : 1];
    return Math.abs(at(tie.from) - at(tie.to));
  }
  return pixelsOf({ ...shape, corners: places.map(([x, y]) => [x * k, y * k]) }, tie) / (tie.angle ? 1 : k);
}

// `truth`: {corners, holes: [{centre, radius, equal: how many are of this size}]} in mm, y down, in the order of `flat`. Gives
// {state, now, asked: [type], wrong: [text]}; `looks`: how many sizes the person only had to look at.
export function person(flat, truth, { digits = 2, most = 80 } = {}) {
  let state = begin(flat);
  const asked = [];
  const wrong = [];
  let looks = 0;
  const places = [...truth.corners, ...truth.holes.map((h) => h.centre)];
  const right = (row) => Number(trueOf(state.shape, row, places, truth.holes, flat.perUnit).toFixed(row.kind === "angle" ? 1 : digits));
  for (;;) {
    const now = settle(state);
    const q = nextOf(state, now);
    now.question = q;
    // Every size of the picture has had a look of its own, and what is there is right.
    if (!q) for (const row of now.list) {
      if (["missing", "read", "unsure"].includes(row.how)) wrong.push(`${row.id} is still ${row.how}`);
      else if (Math.abs(row.value - right(row)) > 2.5 * 10 ** -digits + (row.kind === "angle" ? 0.1 : 0)) wrong.push(`${row.id} ${row.how} ${row.value}, not ${right(row)}`);
    }
    if (!q || asked.length + looks >= most) return { state, now, asked, looks, wrong };
    const { row } = q;
    const value = row?.tie ? right(row) : null;
    const isRight = row?.value !== null && Math.abs(row?.value - value) < 1e-6;
    if (q.type === "each" && isRight) looks += 1;
    else asked.push(q.type);
    if (["each", "look", "line", "clash", "sum", "type", "missing"].includes(q.type) || (q.type === "bare" && !q.like)) state = isRight ? agree(state, row) : answer(state, row, value, String(value));
    else if (q.type === "bare") state = setCount(state, q.like.id, truth.holes[row.tie.round].equal);
    else if (q.type === "count") state = setCount(state, row.id, q.there);
    else if (q.type === "words") state = setWords(state, row.id, null);
    else if (q.type === "place" || q.type === "twice") state = leaveOut(state, row);
    else if (q.type === "same" || q.type === "row") {
      const at = (axis, level) => places[state.shape.levels[axis].indexOf(level)][axis === "x" ? 0 : 1];
      state = inOneLine(state, q.pairs, q.pairs.every(({ axis, a, b }) => Math.abs(at(axis, a) - at(axis, b)) < 1e-6));
    } else if (q.type === "through") state = { ...state, through: true };
    else if (q.type === "loose") state = { ...state, looseSeen: true };
    else if (q.type === "unlike") state = { ...state, odd: true };
    else return { state, now, asked, looks, wrong: [...wrong, `stops at "${q.type}"`] };
  }
}
