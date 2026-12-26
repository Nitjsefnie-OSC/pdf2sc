// The pdf2sc page (#2): opens a drawing and a saved work, and leads through the three steps. The drawing
// stays in this tab: after loading, the page has no right to make a request (engine.js). Original code.

import { MAX_BYTES, read, write } from "./check.js";
import * as engine from "./engine.js";
import { choose, showStep2, startMark, stopMark } from "./mark.js";
import { showSave, startSave } from "./save.js";
import { showScale, startScale, stopScale } from "./scale.js";
import schema from "./schema.js";
import { Stage } from "./stage.js";
import { $, app, ask, hasMarks, isChanged, isTyped, mayLeave, newWork, onPoints, say, stopTask } from "./work.js";

let ready = false;
let example = null;
let waiting = null; // a saved work that waits for its drawing
let opened = null; // {file, info, number}: what the worker has open
let job = 0; // counts what the person opens: an answer to an older one changes nothing

const WHAT = {
  1: "Turn the drawing upright, then set the scale.",
  2: "Choose what you want to mark.",
  3: "Save your work.",
};

function step(n, focus = true) {
  stopTask();
  choose(null);
  app.step = n;
  for (const i of [1, 2, 3]) $(`step-${i}`).hidden = i !== n;
  for (const b of document.querySelectorAll("[data-step]")) {
    if (Number(b.dataset.step) === n) b.setAttribute("aria-current", "step");
    else b.removeAttribute("aria-current");
  }
  ({ 1: showScale, 2: showStep2, 3: showSave })[n]();
  say(WHAT[n]);
  if (focus) {
    $(`title-${n}`).focus({ preventScroll: true });
    scrollTo(0, 0);
  }
}

async function go(n) {
  if (await mayLeave()) step(n);
}

// While a drawing opens nothing can be typed or moved: it would be lost when the drawing is there.
let focused = null;
function busy(on) {
  if (on) focused = document.activeElement;
  for (const e of [document.querySelector(".panel"), $("view")]) e.inert = on;
  if (!on && document.activeElement === document.body) focused?.focus({ preventScroll: true });
}

// A saved work that waits for its drawing; the person can also start without it.
function wait(work) {
  waiting = work;
  $("without").hidden = !work;
}

// Leaves the drawing that is open, after the person was asked.
function putAway() {
  if (app.work) stopTask();
  Object.assign(app, { file: null, saved: app.work ? write(app.work) : "" });
  screen(false);
}

function screen(working) {
  $("start").hidden = working;
  $("work").hidden = !working;
  document.querySelector("main").classList.toggle("working", working);
}

// Has the worker open this page of this drawing.
async function attach(file, number) {
  if (opened?.file !== file || !engine.running()) {
    opened = null;
    const info = await engine.openDrawing(file.blob, file.kind);
    opened = { file, info };
  }
  if (number > opened.info.pages) throw new Error(`This drawing has ${opened.info.pages} pages, and the work was made on page ${number}.`);
  const page = await engine.openPage(number);
  opened.number = number;
  return page;
}

async function detail(matrix, width, height) {
  if (opened?.file !== app.file || opened?.number !== app.work.drawing.page.number || !engine.running()) return null;
  return engine.openDetail(matrix, width, height).catch(() => null); // the page's own picture stays
}

// `saved`: the work as it is in a file, or as it is when nothing is done yet.
function show(file, page, work, saved = write(work)) {
  busy(false);
  if (app.work) stopTask();
  Object.assign(app, { file, work, saved });
  wait(null);
  screen(true);
  $("incomplete").hidden = !page.incomplete;
  const { number, of } = work.drawing.page;
  $("pages").hidden = of < 2;
  $("page").replaceChildren(...Array.from({ length: of }, (_, i) => new Option(`${i + 1} of ${of}`, i + 1, false, i + 1 === number)));
  app.stage.show(page, work);
  step(work.dimensions.length ? 2 : 1);
}

// A work and a drawing belong together when the drawing's hash is the same. Otherwise the person decides.
async function join(work, info, page) {
  const { drawing } = work;
  if (drawing.sha256 === info.sha256) return true;
  const { width, height, unit } = drawing.page;
  if (unit !== page.unit || Math.abs(width - page.width) > 1 || Math.abs(height - page.height) > 1) {
    throw new Error("This is not the drawing that your work was made on: its page has another size. Drop the right drawing.");
  }
  if (!(await ask("This is not the same file that your work was made on. The marks may stand in wrong places. Use it anyway?", "Use it anyway"))) return false;
  Object.assign(drawing, { sha256: info.sha256, kind: info.kind, file_name: null });
  drawing.page.of = info.pages;
  return true;
}

async function openDrawing(file, work) {
  job += 1;
  const mine = job;
  const before = app.file && { file: app.file, number: app.work.drawing.page.number };
  $("example").disabled = true;
  busy(true);
  say(`Opening ${file.name}...`);
  try {
    const number = work?.drawing.page.number ?? 1;
    const page = await attach(file, number);
    if (mine !== job) return;
    const { info } = opened;
    if (work && !(await join(work, info, page))) {
      wait(work);
      say("Your work still waits for its drawing. Drop the right one.");
      return;
    }
    if (mine === job) show(file, page, work ?? newWork(info, number, page));
  } catch (e) {
    if (mine !== job) return;
    if (work) wait(work);
    engine.stop();
    opened = null;
    say(e.message, true);
    // The drawing that is still on the screen gets its worker back.
    if (before && !$("work").hidden) attach(before.file, before.number).then((p) => p.bitmap.close(), () => {});
  } finally {
    if (mine === job) {
      $("example").disabled = false;
      busy(false);
    }
  }
}

const mayReplace = async () => !(isChanged() || isTyped()) || ask("Your work is not saved. Open something else and lose it?", "Yes, lose it");

async function openFiles(list) {
  if (!ready || !list.length) return;
  // A drawing and its saved work are two files. What is dropped beyond that is not left out in silence.
  if (list.length > 2) return say(`These are ${list.length} files. Please drop one drawing at a time, or a drawing together with its saved work. Nothing was opened.`, true);
  const files = await Promise.all([...list].map(async (blob) => ({ blob, name: blob.name, ...(await engine.sniff(blob).catch(() => ({ error: "This file cannot be read." }))) })));
  const wrong = files.find((f) => f.error);
  if (wrong) return say(`${wrong.name}: ${wrong.error}`, true);
  const works = files.filter((f) => f.kind === "work");
  const drawings = files.filter((f) => f.kind !== "work");
  if (works.length > 1 || drawings.length > 1) return say("Please drop one drawing at a time.", true);
  let work = waiting;
  if (works.length) {
    const { file, problems } = works[0].blob.size > MAX_BYTES ? { problems: ["the file: is too large"] } : read(new Uint8Array(await works[0].blob.arrayBuffer()), schema);
    if (problems) return say(`${works[0].name} is no work of this page that can be opened:\n${problems.slice(0, 5).join("\n")}`, true);
    work = file;
  }
  if (!(await mayReplace())) return undefined;
  if (drawings.length) return openDrawing(drawings[0], work);
  if (app.file && app.work.drawing.sha256 === work.drawing.sha256) return openDrawing(app.file, work);
  putAway();
  wait(work);
  const { file_name: name } = work.drawing;
  return say(`Your work with ${work.dimensions.length} dimensions is read. Now drop its drawing here too${name ? `: ${name}` : ""}.`);
}

async function changePage() {
  const number = Number($("page").value);
  const old = app.work.drawing;
  $("page").value = old.page.number;
  if (!(hasMarks() ? await ask("Your marks belong to this page. Go to another page and delete them?", "Delete them and go on") : await mayLeave())) return;
  job += 1;
  const mine = job;
  busy(true);
  say(`Opening page ${number}...`);
  try {
    const page = await attach(app.file, number);
    if (mine !== job) return;
    const work = newWork({ sha256: old.sha256, kind: old.kind, pages: old.page.of }, number, page);
    const fresh = write(work); // what is kept from the page before is still not in a file
    Object.assign(work.drawing, { unit: old.unit, title_block: old.title_block, file_name: old.file_name });
    show(app.file, page, work, fresh);
  } catch (e) {
    if (mine === job) say(e.message, true);
  } finally {
    if (mine === job) busy(false);
  }
}

function startDrop() {
  $("file").onchange = () => {
    openFiles([...$("file").files]);
    $("file").value = "";
  };
  addEventListener("dragover", (e) => {
    e.preventDefault();
    $("drop").classList.add("over");
  });
  addEventListener("dragleave", (e) => {
    if (!e.relatedTarget) $("drop").classList.remove("over");
  });
  addEventListener("drop", (e) => {
    e.preventDefault();
    $("drop").classList.remove("over");
    if (!$("ask").open) openFiles([...e.dataTransfer.files]);
  });
  $("example").onclick = async () => {
    if (!(await mayReplace())) return;
    wait(null);
    openDrawing({ blob: example, kind: "pdf", name: "the example.pdf" });
  };
  $("another").onclick = async () => {
    if (!(await mayReplace())) return;
    putAway();
    say("Ready. Drop your next drawing.");
    $("file").focus();
  };
  $("without").onclick = () => {
    wait(null);
    say("Ready. Your saved work is put away, its file is as it was. Drop a drawing.");
    $("file").focus();
  };
}

function start() {
  app.stage = new Stage($("view"), {
    ...onPoints,
    pick: choosePlace,
    cancel() {
      if (app.step === 1) stopScale();
      if (app.step === 2) stopMark();
    },
    detail,
  });
  // On a narrow page the drawing stays on top when 34 lines of letters have room there, and nothing
  // scrolls to a place under it. A media query does not know how large the letters are now.
  const root = document.documentElement;
  const stage = document.querySelector(".stage");
  const layout = () => {
    const letters = parseFloat(getComputedStyle(root).fontSize);
    const narrow = !matchMedia("(min-width: 62rem)").matches;
    const room = innerHeight >= 34 * letters;
    root.classList.toggle("over", narrow && room);
    root.classList.toggle("tight", narrow && !room);
    root.style.scrollPaddingTop = narrow && room ? `${stage.offsetHeight + 8}px` : "";
  };
  new ResizeObserver(layout).observe(stage);
  addEventListener("resize", layout);
  $("zoom-in").onclick = () => app.stage.zoomBy(1.5);
  $("zoom-out").onclick = () => app.stage.zoomBy(1 / 1.5);
  $("zoom-fit").onclick = () => app.stage.fit();
  for (const b of document.querySelectorAll("[data-step]")) b.onclick = () => go(Number(b.dataset.step));
  $("to-2").onclick = () => go(2);
  $("to-3").onclick = () => go(3);
  $("page").onchange = changePage;
  startScale();
  startMark();
  startSave();
  startDrop();
  addEventListener("beforeunload", (e) => {
    if (isChanged() || isTyped()) e.preventDefault();
  });
}

// A press on a mark, in any step, opens the dimension in step 2.
async function choosePlace(id) {
  if (!(await mayLeave())) return;
  if (!id) {
    if (app.step === 2) choose(null);
    return;
  }
  if (app.step !== 2) step(2, false);
  choose(id);
}

start();
try {
  example = await engine.load();
  engine.lock();
  ready = true;
  $("example").disabled = false;
  say("Ready.");
} catch {
  say("The page did not load completely. Reload it.", true);
}
