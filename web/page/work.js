// What the page holds in common (#2): the work, which is the file of #3 itself, the points that a person
// is setting now, and how the page speaks to the person. Original code.

import { write } from "./check.js";
import { circle, distance } from "./geometry.js";
import { KINDS, POINTS } from "./judge.js";

export const $ = (id) => document.getElementById(id);

export const app = {
  work: null, // the file of docs/format.md, always complete
  file: null, // {blob, kind, name, example} of the drawing
  stage: null,
  saved: "", // the work as it was last saved or opened
  step: 1,
  task: null, // {kind, hints, need, full(points), moved(points), stopped()}: what the points are for
};

export function newWork({ sha256, kind, pages }, number, { width, height, unit }) {
  const round = (n) => Math.round(n * 1000) / 1000;
  return {
    format: "pdf2sc-dimensions",
    version: 1,
    drawing: {
      sha256,
      file_name: null,
      kind,
      page: { number, of: pages, width: round(width), height: round(height), unit },
      turn: 0,
      unit: null,
      scale: null,
      title_block: { part_name: null, drawing_number: null, revision: null, material: null, scale: null },
      views: [],
    },
    dimensions: [],
  };
}

export const hasMarks = () => Boolean(app.work && (app.work.dimensions.length || app.work.drawing.scale));
export const isChanged = () => hasMarks() && write(app.work) !== app.saved;

export function say(message, bad = false) {
  for (const id of ["status", "hint"]) {
    $(id).textContent = message;
    $(id).classList.toggle("bad", bad);
  }
}

// Asks before something is lost. Resolves to true or false; Escape is false.
export function ask(question, yes) {
  const box = $("ask");
  $("ask-text").textContent = question;
  $("ask-yes").textContent = yes;
  box.returnValue = "";
  if (!box.open) box.showModal();
  return new Promise((done) => {
    $("ask-yes").onclick = () => box.close("yes");
    $("ask-no").onclick = () => box.close("");
    box.onclose = () => done(box.returnValue === "yes");
  });
}

const tidy = (p) => p.map((n) => Math.round(n * 100) / 100);

// Starts to collect points for `task`. With points it starts complete: they can only be moved.
export function collect(task, points = []) {
  app.task = task;
  const tool = Boolean(task) && points.length < (task.need ?? 0);
  app.stage.set({ tool, points: [...points], kind: task?.kind ?? null });
  $("view").classList.toggle("set", tool);
  if (tool) hint();
}

export function stopTask() {
  const { task } = app;
  collect(null);
  task?.stopped?.();
}

function hint() {
  const n = app.stage.points.length;
  say(`${app.task.hints[n]} (${n + 1} of ${app.task.need})`);
}

export const onPoints = {
  tap(at) {
    const { stage, task } = app;
    const p = tidy(at);
    if (!stage.onPage(p)) return say("That is beside the drawing. Press on the drawing.", true);
    if (stage.points.some((q) => distance(p, q) < 0.05)) return say("This is the same place as before. Press another one.", true);
    const points = [...stage.points, p];
    if (["diameter", "radius"].includes(task.kind) && points.length === 3 && !circle(...points)) {
      return say("These three places are nearly on a line. Press a third one farther round the circle.", true);
    }
    stage.set({ points });
    if (points.length < task.need) return hint();
    stage.set({ tool: false });
    $("view").classList.remove("set");
    say("Drag a point to move it.");
    return task.full(points);
  },
  move(i, at) {
    const points = app.stage.points.map((p, k) => (k === i ? tidy(at) : p));
    if (points.some((p, k) => points.slice(0, k).some((q) => distance(p, q) < 0.05))) return;
    if (["diameter", "radius"].includes(app.task?.kind) && points.length === 3 && !circle(...points)) return;
    app.stage.set({ points });
    app.task?.moved?.(points);
  },
  back() {
    if (!app.stage.tool || !app.stage.points.length) return;
    app.stage.set({ points: app.stage.points.slice(0, -1) });
    hint();
  },
};

export const needs = (kind) => POINTS[kind];
export const HINTS = {
  length: ["Press one end of the length.", "Press its other end."],
  diameter: ["Press a place on the circle.", "Press a second place on the circle.", "Press a third one. Far apart is best."],
  radius: ["Press one end of the curve.", "Press its middle.", "Press its other end."],
  angle: ["Press the corner of the angle.", "Press a place on one side, far from the corner.", "Press a place on the other side."],
  note: ["Press where the note stands."],
};
export { KINDS };
