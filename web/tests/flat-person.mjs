// Plays the person at the list of sizes of a flat outline (#31): answers each question with what the drawing means, counts
// the answers, and looks for a value that is wrong and that nobody asked about. Original code.

import { agree, answer, begin, inOneLine, leaveOut, oddly, settle } from "../page/flat-state.js";
import { pixelsOf } from "../page/flat-solve.js";

// What a tie measures on the true part, whose corners are {x, y} in mm in the order of the outline.
function trueOf(shape, tie, corners, k) {
  const drawn = { ...shape, corners: corners.map(([x, y]) => [x * k, y * k]), at: null };
  if (tie.axis) {
    // A level: any corner that lies on it.
    const at = (level) => corners[shape.corners.findIndex((_, i) => shape.levels[tie.axis][i] === level)][tie.axis === "x" ? 0 : 1];
    return Math.abs(at(tie.from) - at(tie.to));
  }
  return pixelsOf(drawn, tie) / (tie.angle ? 1 : k);
}

// `corners`: the true ones in mm, y down, in the order of `flat.corners`. Gives {state, now, asked: [type], wrong: [text]}.
export function person(flat, corners, { digits = 2, most = 40 } = {}) {
  let state = begin(flat);
  const asked = [];
  const wrong = [];
  const right = (row) => Number(trueOf(state.shape, row.tie, corners, flat.perUnit).toFixed(row.kind === "angle" ? 1 : digits));
  for (;;) {
    const now = settle(state);
    const { question: q } = now;
    // Read or worked out without a word: that must be right at every moment, unless this very row is asked about.
    if (!q) for (const row of now.list) {
      if (row.how === "missing") wrong.push(`${row.id} is still missing`);
      else if (Math.abs(row.value - right(row)) > 2.5 * 10 ** -digits + (row.kind === "angle" ? 0.1 : 0)) wrong.push(`${row.id} ${row.how} ${row.value}, not ${right(row)}`);
    }
    if (!q || asked.length >= most) return { state, now, asked, wrong };
    asked.push(q.type);
    if (["look", "line", "clash", "sum", "type", "missing"].includes(q.type)) {
      const value = right(q.row);
      state = q.row.value !== null && Math.abs(q.row.value - value) < 1e-6 ? agree(state, q.row) : answer(state, q.row, value, String(value));
    } else if (q.type === "same") {
      const at = (level) => corners[state.shape.corners.findIndex((_, i) => state.shape.levels[q.axis][i] === level)][q.axis === "x" ? 0 : 1];
      state = inOneLine(state, q, Math.abs(at(q.a) - at(q.b)) < 1e-6);
    } else if (q.type === "loose") state = leaveOut(state, q);
    else if (q.type === "unlike") state = oddly(state);
    else return { state, now, asked, wrong: [...wrong, `stops at "${q.type}"`] };
  }
}
