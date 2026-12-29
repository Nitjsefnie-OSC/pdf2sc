// The legend under the drawing (#139): only the signs that are on it now, each with its picture, its color in words and what
// it means. The pictures have white paper under them, as the drawing has it in each theme. Original code.

import { COLORS } from "./paint.js";
import { $ } from "./work.js";

const TICKS = "M4 3v12M36 3v12";
const LINE = "M4 9h32";
const DIAMOND = "M20 2l7 7l-7 7l-7 -7z";
const SQUARE = "M14 3h12v12h-12z";
const DOTS = "M18 5v0M18 9v0M18 13v0M22 5v0M22 9v0M22 13v0"; // as in grips.js

// What stands in the legend: [{color, words, lines, ticks, dashed, width, filled, dots}]. `marks`: what drawMarks wrote down of each mark:
// {color, spot, hand}; `grips`: how many squares there are to drag; `points`: how many places are set and not yet a size;
// `asked`: they are what the page asks for (make.js); `cross`: is the cross of the keys there; `framed`: has a text a frame;
// `step`: 1 is the scale.
export function entries({ marks, grips = 0, points = 0, asked = false, cross = false, framed = false, step = 2 }) {
  const of = (color) => marks.filter((m) => m.color === color);
  // A note is a diamond and has no line.
  const sign = (list, dashed) => (list.every((m) => m.spot) ? { lines: DIAMOND, filled: true } : { lines: LINE, ticks: TICKS, dashed });
  const out = [];
  const [fine, open] = [of(COLORS.fine), of(COLORS.open)];
  if (fine.length) {
    const hands = fine.filter((m) => m.hand).length;
    const words = !hands ? "read from the drawing" : hands === fine.length ? "marked by you" : "read, or marked by you";
    out.push({ color: COLORS.fine, words: `Blue: ${words}`, ...sign(fine, false) });
  }
  if (open.length) {
    const look = sign(open, true);
    out.push({ color: COLORS.open, words: `Red${look.dashed ? ", dashed" : ""}: please look`, ...look });
  }
  if (framed || of(COLORS.chosen).length) out.push({ color: COLORS.chosen, words: "Brown: the one you chose", lines: LINE, ticks: TICKS, width: 4 });
  const purple = (words, lines, dots = null) => out.push({ color: COLORS.next, words: `Purple: ${words}`, lines, filled: Boolean(dots), dots });
  if (grips) purple(`drag to ${step === 1 ? "set the scale" : "move the mark"}`, SQUARE, DOTS);
  else if (asked) purple("the place that the question is about", `${LINE}${TICKS}`);
  else if (points) purple("the places you pressed", "M14 3l12 12M26 3l-12 12");
  else if (cross) purple("the arrow keys move this cross", "M20 1v5M20 12v5M8 9h8M24 9h8");
  return out;
}

const svg = (tag, attributes, ...children) => {
  const e = document.createElementNS("http://www.w3.org/2000/svg", tag);
  for (const [name, value] of Object.entries(attributes)) e.setAttribute(name, value);
  e.append(...children);
  return e;
};

function item({ color, words, lines, ticks, dashed, width = 2.5, filled, dots }) {
  const path = (d, more = {}) => svg("path", { d, stroke: color, "stroke-width": width, ...more });
  const parts = [path(lines, { ...(dashed && { "stroke-dasharray": "5 6" }), ...(filled && { fill: color }) })];
  if (ticks) parts.push(path(ticks));
  if (dots) parts.push(path(dots, { stroke: "#fff" }));
  const li = document.createElement("li");
  li.append(svg("svg", { viewBox: "0 0 40 18", "aria-hidden": "true" }, ...parts), words);
  return li;
}

let shown = "";

// Called each time the drawing is painted; the page changes only when the signs do.
export function showLegend(now) {
  const list = entries(now);
  const key = JSON.stringify(list);
  if (key === shown) return;
  shown = key;
  $("legend").replaceChildren(...list.map(item));
  $("legend").hidden = !list.length;
}
