// What to press next (#32), where the person looks: under the button that was pressed, and beside the pointer. A
// small picture shows the presses 1, 2, 3 with the present one lit. The same words are in #hint, which a screen
// reader speaks, so the two copies here are not spoken a second time. Original code; browser APIs only.

const $ = (id) => document.getElementById(id);

// The lines of each picture, and where its presses are, on a field of 96 x 60.
const PICTURES = {
  length: ["M14 14v32M82 14v32M14 30h68", [[14, 30], [82, 30]]],
  diameter: ["M24 30a24 24 0 1 0 48 0a24 24 0 1 0 -48 0", [[48, 10], [66, 44], [30, 44]]],
  radius: ["M14 50A44 44 0 0 1 82 50", [[14, 48], [48, 18], [82, 48]]],
  angle: ["M72 12L18 48H84M46 48a28 28 0 0 0 -5 -15", [[68, 14], [18, 46], [80, 46]]],
  note: ["M30 14h52M30 30h52M30 46h34", [[16, 30]]],
};

function svg(tag, attributes, ...children) {
  const e = document.createElementNS("http://www.w3.org/2000/svg", tag);
  for (const [name, value] of Object.entries(attributes)) e.setAttribute(name, value);
  e.append(...children);
  return e;
}

function picture(kind, now) {
  const [lines, places] = PICTURES[kind];
  return svg("svg", { viewBox: "0 0 96 60" }, svg("path", { d: lines }), ...places.map(([x, y], i) => {
    const state = i < now ? "done" : i === now ? "now" : "later";
    return svg("g", { class: state }, svg("circle", { cx: x, cy: y, r: i === now ? 13 : 9 }), svg("text", { x, y: y + 5 }, String(i + 1)));
  }));
}

const GAP = 28; // pixels between the pointer and the tip
let on = false;
let docked = false; // the tip stands at the upper edge of the drawing, for fingers
let finger = false; // what was used last

function dock(yes) {
  docked = yes;
  $("tip").classList.toggle("docked", yes);
}

// A browser does not say for sure whether there is a mouse: what is used counts. For a finger the drawing moves down to
// make room for the tip, so that waits for the next words: nothing moves away under a finger that is pressing.
export function startGuide() {
  finger = matchMedia("(hover: none)").matches;
  dock(finger);
  addEventListener("pointermove", (e) => {
    if (e.pointerType !== "mouse") return;
    finger = false;
    if (docked) dock(false);
  });
  addEventListener("pointerdown", (e) => { finger ||= e.pointerType === "touch"; });
}

let words = "";

function show(text, bad) {
  if (finger && !docked) dock(true);
  for (const id of ["guide-text", "tip-text"]) $(id).textContent = text;
  for (const id of ["guide", "tip"]) $(id).classList.toggle("bad", bad);
}

// Shows step `now` (0, 1, 2) of a kind. `button`: the one that was pressed.
export function guide(kind, now, text, button) {
  const box = $("guide");
  const first = !on;
  if (first) {
    // In the tools it stands in the row under its button (style.css), else under the line of its button.
    (button.closest(".tools") ? button : button.closest(".buttons")).after(box);
    on = true;
  }
  words = text;
  for (const id of ["guide-picture", "tip-picture"]) $(id).replaceChildren(picture(kind, now));
  show(text, false);
  $("one-back").hidden = now === 0;
  for (const id of ["guide", "tip"]) $(id).hidden = false;
  if (first && !document.documentElement.classList.contains("tight")) box.scrollIntoView({ block: "nearest" });
}

export function endGuide() {
  on = false;
  for (const id of ["guide", "tip"]) $(id).hidden = true;
}

// A press that cannot be taken is told in the same places; with the next one the step stands there again.
export function guideSays(text, bad) {
  if (on) show(bad ? text : words, bad);
}

// Beside the pointer or the cross at `at` on the drawing; null: it is not there. `points`: those that are set.
export function pointAt(at, points = []) {
  const tip = $("tip");
  tip.classList.toggle("away", !at);
  if (!at || docked || tip.hidden) return;
  const view = $("view");
  const [w, h] = [tip.offsetWidth, tip.offsetHeight];
  // On the side of the pointer where it covers the least of the points and of the lines between them.
  const way = [...points, at];
  const seen = way.slice(1).flatMap((q, i) => Array.from({ length: 21 }, (_, k) => [0, 1].map((j) => way[i][j] + (k / 20) * (q[j] - way[i][j]))));
  let best = null;
  for (const down of [true, false]) for (const right of [true, false]) {
    const [x, y] = [right ? at[0] + GAP : at[0] - GAP - w, down ? at[1] + GAP : at[1] - GAP - h];
    const out = x < 0 || y < 0 || x + w > view.clientWidth || y + h > view.clientHeight;
    const covers = (out ? 1000 : 0) + seen.filter(([a, b]) => a > x - 12 && a < x + w + 12 && b > y - 12 && b < y + h + 12).length;
    if (!best || covers < best.covers) best = { x, y, covers };
  }
  tip.style.left = `${view.offsetLeft + Math.max(0, best.x)}px`;
  tip.style.top = `${view.offsetTop + Math.max(0, best.y)}px`;
}
