// Step 3 (#2): what is still open, and the two files that the person can save. Original code.

import { problems, write } from "./check.js";
import { generalLine, notUsed } from "./general.js";
import { flags, isOpen, scaleProblem } from "./judge.js";
import { newKey } from "./mark.js";
import { picture } from "./paint.js";
import { largest, leftOut } from "./proposals.js";
import schema from "./schema.js";
import { unitLine, why } from "./unit.js";
import { showTolerance, showValue } from "./values.js";
import { $, app, KINDS, say } from "./work.js";
import { pack } from "./with-picture.js";

function download(blob, name) {
  const a = document.createElement("a");
  a.href = URL.createObjectURL(blob);
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 60_000);
}

// The texts that are in no dimension are not in the file: said once more before it is saved.
const rest = () => {
  const n = leftOut().length;
  return n ? ` ${n} ${n === 1 ? "text" : "texts"} of the drawing ${n === 1 ? "is" : "are"} not taken as sizes and will not be in the file: they stand below the list in step 2.` : "";
};

const stem = () => app.work.drawing.file_name?.replace(/\.[^.]*$/, "") || "drawing";

export function showSave() {
  const { drawing, dimensions } = app.work;
  const open = dimensions.map((d, i) => ({ d, i, found: flags(d, drawing) })).filter(({ found }) => isOpen(found));
  const n = dimensions.length;
  const wrong = scaleProblem(drawing);
  $("summary").textContent = !n ? "You have not marked any dimension yet."
    : `${n} ${n === 1 ? "dimension" : "dimensions"}, ${open.length ? `${open.length} still open:` : "none of them open."}${drawing.scale ? "" : " The scale is not set, so the numbers are not checked against the drawing."}${wrong ? ` ${wrong}` : ""}${rest()}`;
  const { warning, check } = why(drawing, app.result);
  $("unit-saved").textContent = unitLine(drawing, largest(app.work), warning);
  $("unit-saved").classList.toggle("look", check);
  $("general-saved").textContent = `${generalLine(drawing, app.result)}${notUsed()}`;
  $("general-saved").classList.toggle("look", !["drawing", "person"].includes(drawing.general_tolerance?.from));
  $("summary").classList.toggle("good", n > 0 && !open.length && Boolean(drawing.scale) && !wrong);
  $("open-list").replaceChildren(...open.map(({ d, i, found }) => {
    const li = document.createElement("li");
    const what = [d.value === null ? "" : `${showValue(d)} ${showTolerance(d.tolerance)}`.trim(), d.name].filter(Boolean).join(", ");
    li.textContent = `${i + 1}. ${`${KINDS[d.kind]} ${what}`.trim()}: ${found.filter((f) => f.flag !== "corrected").map((f) => f.text).join(". ")}`;
    return li;
  }));
  $("keep-name").checked = drawing.file_name !== null;
  const held = drawing.kind !== "pdf"; // a picture goes into the file, a PDF stays beside it
  for (const id of ["together", "sizes"]) $(id).hidden = !held;
  $("alone").hidden = held;
}

// The work as text for a file, or null when it cannot be saved: then the page has said why.
function ready() {
  const wrong = problems(app.work, schema);
  if (wrong.length) {
    say(`Not saved, this is a mistake of the page: ${wrong[0]}. Please report it.`, true);
    return null;
  }
  for (const d of app.work.dimensions) d.key ??= newKey(); // from an older file, or from a program
  return write(app.work);
}

const isSaved = (text) => Object.assign(app, { saved: text, untouched: null });

function saveSizes() {
  const text = ready();
  if (!text) return;
  const { pasted } = app.file;
  if (!pasted || app.work.drawing.kind === "pdf") isSaved(text); // a pasted picture may be in no file yet; a PDF was pasted from its file
  download(new Blob([text], { type: "application/json" }), `${stem()}.pdf2sc.json`);
  say(app.work.drawing.kind === "pdf" ? "Your work is saved. Keep the file together with your drawing."
    : `The sizes are saved, without the picture.${pasted ? " You pasted this picture: to go on later, save your work with the picture too." : ""}`);
}

async function saveWithPicture() {
  const { file, work } = app;
  const text = ready();
  if (!text) return;
  say("Saving...");
  try {
    download(await pack(text, file, work.drawing), `${stem()}.pdf2sc-work.json`);
    if (app.work !== work) return;
    isSaved(text);
    say("Your work is saved, with the picture in it. To go on later, drop this one file on the page.");
  } catch (e) {
    say(`Not saved. ${e.message} You can save only the sizes, and keep that file together with your picture.`, true);
  }
}

export function startSave() {
  $("keep-name").onchange = () => {
    app.work.drawing.file_name = $("keep-name").checked ? [...app.file.name].slice(0, 255).join("") : null;
  };
  $("save-work").onclick = () => (app.work.drawing.kind === "pdf" ? saveSizes() : saveWithPicture());
  $("save-sizes").onclick = saveSizes;
  $("save-picture").onclick = async () => {
    say("Making the picture...");
    try {
      download(await picture(app.stage.page.bitmap, app.work, app.stage.places, app.stage.avoid), `${stem()}-marked.png`);
      say("The picture is saved. It shows your drawing: share it only if you may.");
    } catch (e) {
      say(e.message, true);
    }
  };
}
