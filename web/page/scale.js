// Step 1 (#2): the page, its turn, the unit and the scale. The unit is filled in, with the reason and the
// size of the part beside it (#30, unit.js): millimeters read as inches make a wrong part. Original code.

import { distance, straighten, tidyTurn } from "./geometry.js";
import { perPage, scaleProblem } from "./judge.js";
import { parseValue, plain, showValue, unitSign } from "./values.js";
import { largest, setUnit } from "./filled-in.js";
import { showReading } from "./proposals.js";
import { remember, why, WORDS } from "./unit.js";
import { $, app, collect, forms, goToView, HINTS, mayLeave, say, stopTask } from "./work.js";

const units = () => [...document.querySelectorAll('input[name="unit"]')];

let turned = () => {}; // app.js: a scan that is turned by hand is read again

function turnTo(degrees) {
  app.work.drawing.turn = tidyTurn(degrees);
  turned();
  app.stage.fit();
  showScale();
}

function askScale() {
  $("scale-form").hidden = false;
  $("scale-error").textContent = "";
  $("distance").focus();
}

let before = null; // the scale as it was before one of its ends was moved

const scaleTask = () => ({
  kind: "length",
  need: 2,
  hints: HINTS.length,
  full: askScale,
  moved(points) {
    const { scale } = app.work.drawing;
    if (!scale || !$("scale-form").hidden) return; // not set yet, or its number is being typed
    before ??= { ...scale };
    [scale.from, scale.to] = points;
    showScale(false);
    $("undo-scale").hidden = false;
    say("The scale has changed: you have moved an end of its length.");
  },
  stopped() {
    $("scale-form").hidden = true;
  },
  stop: "scale",
  grips: true,
});

// What is typed in step 1 and not kept yet: the known length, or a turn while its field has the focus.
function typed() {
  const text = $("distance").value.trim();
  if (text && !$("scale-form").hidden) return `the known length (${text})`;
  const turn = $("turn");
  return app.work && app.step === 1 && (turn.validity.badInput || Number(turn.value) !== app.work.drawing.turn) ? "the new turn" : "";
}

export async function stopScale() {
  if (!(await mayLeave())) return;
  stopTask();
  showScale();
  say("Turn the drawing upright, then set the scale.");
}

// Shows the state of step 1; with `points`, the two ends of the scale stay on the drawing and can be moved.
export function showScale(points = true) {
  const { turn, unit, scale, page } = app.work.drawing;
  if (points) {
    before = null;
    $("undo-scale").hidden = true;
  }
  showReading();
  $("turn").value = turn;
  showUnit();
  $("projection").value = app.work.drawing.projection ?? "";
  $("set-scale").textContent = scale ? "Mark another known length" : "Mark a known length";
  const wrong = scaleProblem(app.work.drawing);
  $("scale-now").classList.toggle("good", Boolean(scale) && !wrong);
  $("scale-now").classList.toggle("bad", Boolean(wrong));
  if (wrong) $("scale-now").textContent = wrong;
  else if (scale) {
    const size = [page.width, page.height].map((n) => plain(n * perPage(app.work.drawing), 0)).join(" x ");
    $("scale-now").textContent = `The scale is set: the marked length is ${showValue({ kind: "length", text: scale.text, value: scale.distance, unit })}. The whole page is then ${size}${unitSign(unit)} at the size of the part.`;
  } else $("scale-now").textContent = "The scale is not set yet. You can mark dimensions without it, but then the page cannot check your numbers.";
  if (points && app.step === 1 && !app.stage.tool && $("scale-form").hidden) {
    if (scale) collect(scaleTask(), [scale.from, scale.to]);
    else collect(null);
  }
}

// Which unit it is, why, and how large the part is with it.
function showUnit() {
  const { drawing } = app.work;
  for (const radio of units()) radio.checked = radio.value === drawing.unit;
  const { text, check } = why(drawing, app.result);
  $("unit-why").textContent = text;
  $("unit-why").classList.toggle("look", check);
  const size = largest(app.work);
  $("unit-size").textContent = size && `Largest size: ${size}`;
}

// Also a press on the unit that is filled in already: then the person has chosen it.
function chooseUnit({ value: unit }) {
  const changed = app.work.drawing.unit !== unit;
  setUnit(app.work, unit);
  app.work.drawing.unit_from = "person";
  remember(unit);
  $("scale-error").textContent = "";
  showScale();
  say(`The drawing is in ${WORDS[unit]}.${changed ? " Your numbers are the same as before." : ""}`);
}

function setScale(e) {
  e.preventDefault();
  const { drawing } = app.work;
  const wrong = (text, field) => {
    $("scale-error").textContent = text;
    field.focus();
  };
  const { value, error } = parseValue($("distance").value, "length", drawing.unit);
  if (error) return wrong(error, $("distance"));
  const [from, to] = app.stage.points;
  drawing.scale = { from, to, distance: value, text: $("distance").value.trim() };
  $("scale-form").hidden = true;
  collect(null);
  showScale();
  const long = distance(from, to) / Math.max(drawing.page.width, drawing.page.height);
  say(long < 0.1 ? "The scale is set. This length is short: a longer one gives a better scale." : "The scale is set.");
  return $("to-2").focus();
}

export function startScale(onTurned) {
  turned = onTurned;
  $("turn-left").onclick = () => turnTo(app.work.drawing.turn - 90);
  $("turn-right").onclick = () => turnTo(app.work.drawing.turn + 90);
  forms.push(typed);
  $("turn").onchange = () => {
    const n = $("turn").valueAsNumber;
    if (!Number.isFinite(n)) say("The turn must be a number of degrees, such as 1.2. It is as before.", true);
    turnTo(Number.isFinite(n) ? n : app.work.drawing.turn);
  };
  $("straighten").onclick = async () => {
    if (!(await mayLeave())) return;
    stopTask();
    collect({
      kind: "length",
      need: 2,
      stop: "straighten",
      hints: ["Press one end of a line that should be level or upright.", "Press the other end of this line."],
      full([p, q]) {
        const before = app.work.drawing.turn;
        collect(null);
        turnTo(straighten(p, q, before));
        say(`Straightened: the drawing is now turned by ${app.work.drawing.turn} degrees.`);
      },
    });
    goToView();
  };
  $("undo-scale").onclick = async () => {
    if (!(await mayLeave())) return;
    app.work.drawing.scale = before;
    stopTask();
    showScale();
    say("The scale is as it was before.");
  };
  $("set-scale").onclick = async () => {
    if (!(await mayLeave())) return;
    stopTask();
    $("distance").value = "";
    collect(scaleTask());
    goToView();
  };
  $("projection").onchange = () => { app.work.drawing.projection = $("projection").value || null; };
  $("scale-form").onsubmit = setScale;
  for (const id of ["stop-straighten", "stop-scale", "scale-cancel"]) $(id).onclick = stopScale;
  for (const radio of units()) {
    radio.onclick = () => chooseUnit(radio);
    // The browser makes no click of a key on the unit that is chosen already.
    radio.onkeydown = (e) => {
      if (e.key === "Enter" || (e.key === " " && radio.checked)) chooseUnit(radio);
    };
  }
}
