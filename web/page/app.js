// The pdf2sc page (#2): opens a drawing and a saved work, and leads through the three steps. The drawing
// stays in this tab: after loading, the page has no right to make a request (engine.js). Original code.

import { startBring } from "./bring.js";
import { MAX_BYTES, newest, read, write } from "./check.js";
import * as engine from "./engine.js";
import { giveUnit } from "./filled-in.js";
import { carryGeneral } from "./general.js";
import { pointAt, startGuide } from "./guide.js";
import { choose, openNext, showStep2, startMark, startOther, stopMark } from "./mark.js";
import { moveMark } from "./move.js";
import { onOther, QUESTION } from "./other-drawing.js";
import { propose, showReading, startProposals } from "./proposals.js";
import { showSave, startSave } from "./save.js";
import { startAgain } from "./scan-again.js";
import { leaveScan, orScan, startScan } from "./scan-page.js";
import { showScale, startScale, stopScale } from "./scale.js";
import schemas from "./schema.js";
import { Stage } from "./stage.js";
import { carryTitle } from "./title-block.js";
import { $, app, ask, goToView, hasMarks, isChanged, isTyped, mayLeave, newWork, onPoints, say, stopTask } from "./work.js";
import { unpack } from "./with-picture.js";

let ready = false;
let example = null;
let waiting = null; // a saved work that waits for its drawing
let opened = null; // {file, info, number}: what the worker has open
let job = 0; // counts what the person opens: an answer to an older one changes nothing

const WHAT = {
  1: "Turn the drawing upright, then set the scale.",
  look: "Press a size to look at it.",
  read: "The page has read this drawing. Look at the unit and the scale, then at each size.",
  moved: "Your saved work is on another drawing now, and none of its sizes is confirmed for it. Look first at what has changed, and at the unit and the scale.",
  picture: "The page cannot read the numbers in a picture: you mark each size and type its number, and the page measures whether it fits the drawing.",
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
  const { dimensions } = app.work;
  const proposals = dimensions.some((d) => d.read_by.who === "reader" && !d.confirmed);
  const look = n === 2 && dimensions.some((d) => !d.confirmed);
  say(look ? WHAT.look : proposals && n === 1 ? (app.reading?.moved ? WHAT.moved : WHAT.read) : n === 1 && app.work.drawing.kind !== "pdf" ? WHAT.picture : WHAT[n]);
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

// What the open page says by itself. It never stops the person: without it all works by hand.
// `turn`: how the person has turned it in a saved work; null: nobody has.
const readNow = (mine, page, turn = null) => engine.readPage().catch(() => ({ state: "failed", sizes: [], others: [], scale: { state: "none" } })).then((r) => (mine === job ? orScan(r, page, turn, () => mine === job) : r));

// Gives the drawing on the screen its worker back, after something took too long there.
async function revive() {
  const { file, work } = app;
  const mine = job;
  const page = await attach(file, work.drawing.page.number).catch(() => null);
  page?.bitmap.close();
  return Boolean(page) && mine === job && app.file === file;
}

let late = 0; // how often a sharp picture of this page took too long
async function detail(matrix, width, height) {
  const { file, work } = app;
  if (late > 1 || !file) return null;
  if (opened?.file !== file || opened?.number !== work.drawing.page.number || !engine.running()) {
    if ($("view").inert || !(await revive())) return null; // something else is opening now
  }
  try {
    return await engine.openDetail(matrix, width, height);
  } catch {
    if (engine.running() || app.file !== file) return null; // the page's own picture stays
    late += 1;
    if (late > 1) say("This drawing is too heavy to be shown sharply here. You see a coarser picture of it.", true);
    return null;
  }
}

// What the page read, for the drawing: which numbers stay free of tags, and what is in doubt.
function onStage() {
  const { reading } = app;
  Object.assign(app.stage, { reading, places: reading?.places ?? null, avoid: reading ? [...reading.result.others.map((o) => o.box), ...(reading.result.joined ?? [])] : [] });
}

// `saved`: the work as it is in a file, or as it is when nothing is done yet (`untouched`). `given`: a saved work had no
// unit and has got one, so the person sees that first.
function show(file, page, work, saved, untouched, given = false) {
  busy(false);
  if (app.work) stopTask();
  Object.assign(app, { file, work, saved, untouched: untouched ? saved : null });
  onStage();
  late = 0;
  wait(null);
  screen(true);
  $("incomplete").hidden = !page.incomplete;
  $("first-only").hidden = !opened?.info.several;
  const { number, of } = work.drawing.page;
  $("pages").hidden = of < 2;
  $("page").replaceChildren(...Array.from({ length: of }, (_, i) => new Option(`${i + 1} of ${of}`, i + 1, false, i + 1 === number)));
  app.stage.show(page, work);
  step(work.dimensions.length && !app.reading?.first && !app.reading?.moved && !given ? 2 : 1);
  if (app.reading?.moved) say(WHAT.moved);
}

// A work and a drawing belong together when the drawing's hash is the same. Otherwise the person decides. Returns
// "same", "other" (the person wants it on this one), or null. The work itself stays as it is.
async function join(work, info, page, { inside, sum }) {
  const { drawing } = work;
  const { width, height, unit, of } = drawing.page;
  // The picture in a saved work is not the person's file byte by byte, and has a hash of its own (#36).
  const same = (sum ?? drawing.sha256) === info.sha256;
  if (!same && inside) throw new Error("Your saved work is damaged: the picture in it is not the one that its marks were made on.");
  if (unit !== page.unit || Math.abs(width - page.width) > 1 || Math.abs(height - page.height) > 1 || (same && (of !== info.pages || drawing.kind !== info.kind))) {
    throw new Error(same ? "Your saved work is damaged: it names this drawing, but another page size, unit or number of pages. Its marks cannot be trusted."
      : "This is not the drawing that your work was made on: its page has another size. Drop the right drawing.");
  }
  if (same) return "same";
  return (await ask(QUESTION, "Use it anyway")) ? "other" : null;
}

async function openDrawing(file, work) {
  job += 1;
  leaveScan();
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
    const how = work && await join(work, info, page, file);
    if (work && !how) {
      wait(work);
      say("Your work still waits for its drawing. Drop the right one.");
      return;
    }
    if (mine !== job) return;
    say(`Reading ${file.name}...`);
    const result = await readNow(mine, page, how === "same" ? work.drawing.turn : null);
    if (mine !== job) return;
    const given = how === "same" && !work.drawing.unit; // on another drawing onOther chooses it
    if (given) giveUnit(work, result);
    const kept = work && write(work);
    const now = how === "other" ? onOther(work, info, page, result) : work ?? newWork(info, number, page);
    if (how !== "other") propose(now, result, !work);
    show(file, page, now, kept ?? write(now), !work, given);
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

async function openFiles(list, pasted = false) {
  if (!ready || !list.length) return;
  // A drawing and its saved work are two files. What is dropped beyond that is not left out in silence.
  if (list.length > 2) return say(`These are ${list.length} files. Please drop one drawing at a time, or a drawing together with its saved work. Nothing was opened.`, true);
  const files = await Promise.all([...list].map(async (blob) => ({ blob, name: blob.name, pasted, ...(await engine.sniff(blob).catch(() => ({ error: "This file cannot be read." }))) })));
  const wrong = files.find((f) => f.error);
  if (wrong) return say(`${wrong.name}: ${wrong.error}`, true);
  const works = files.filter((f) => f.kind === "work");
  const drawings = files.filter((f) => f.kind !== "work");
  if (works.length > 1 || drawings.length > 1) return say("Please drop one drawing at a time.", true);
  let work = waiting;
  if (works[0]?.holds) {
    const { work: held, file, problems } = await unpack(works[0].blob);
    if (problems) return say(`${works[0].name} is no work of this page that can be opened:\n${problems.slice(0, 5).join("\n")}`, true);
    work = held;
    if (!drawings.length) drawings.push(file);
  } else if (works.length) {
    const { file, problems } = works[0].blob.size > MAX_BYTES ? { problems: ["the file: is too large"] } : read(new Uint8Array(await works[0].blob.arrayBuffer()), schemas);
    if (problems) return say(`${works[0].name} is no work of this page that can be opened:\n${problems.slice(0, 5).join("\n")}`, true);
    work = newest(file);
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
  const [before, was] = [app.work, app.result];
  $("page").value = old.page.number;
  if (!(hasMarks() ? await ask("Your marks belong to this page. Go to another page and delete them?", "Delete them and go on") : await mayLeave())) return;
  job += 1;
  const mine = job;
  busy(true);
  say(`Opening page ${number}...`);
  try {
    const page = await attach(app.file, number);
    if (mine !== job) return;
    const result = await readNow(mine, page);
    if (mine !== job) return;
    const work = newWork({ sha256: old.sha256, kind: old.kind, pages: old.page.of }, number, page);
    propose(work, result, true, null, old);
    const fresh = write(work); // what is kept from the page before is still not in a file
    Object.assign(work.drawing, { title_block: carryTitle(old.title_block, was?.title, work.drawing.title_block), file_name: old.file_name });
    carryGeneral(before, was, work);
    show(app.file, page, work, fresh, true);
  } catch (e) {
    if (mine === job) say(e.message, true);
  } finally {
    if (mine === job) busy(false);
  }
}

function startOpening() {
  startBring(openFiles);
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
      if (app.step === 2 && app.stage.moving) moveMark(false);
      else if (app.step === 2) stopMark();
    },
    detail,
    point: pointAt,
  });
  $("one-back").onclick = () => {
    onPoints.back();
    goToView();
  };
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
  startGuide();
  startScan();
  startScale(startAgain({
    begin() {
      job += 1;
      busy(true);
      return job;
    },
    going: (mine) => mine === job,
    attach,
    end(mine) {
      if (mine !== job) return;
      busy(false);
      onStage();
      if (app.step === 1) showScale();
      if (app.step === 2) showStep2();
      if (app.step === 3) showSave();
    },
  }));
  startMark();
  startSave(async (id) => {
    await choosePlace(id);
    $("place").focus({ preventScroll: true });
  });
  startProposals({
    scale: showScale,
    list: showStep2,
    next: openNext,
    hand() {
      Object.assign(app.stage, { places: null, avoid: [], reading: null });
      step(1);
      showReading();
    },
    take: startOther,
  });
  startOpening();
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
