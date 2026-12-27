// Step 3 (#2): what is still open, and the two files that the person can save. Original code.

import { flags, isOpen, scaleProblem } from "./judge.js";
import { newKey } from "./mark.js";
import { picture } from "./paint.js";
import { leftOut } from "./proposals.js";
import { savable } from "./savable.js";
import schemas from "./schema.js";
import { showTolerance, showValue } from "./values.js";
import { $, app, KINDS, say } from "./work.js";

let taken = null; // the lines that a press has just taken out of a work

function download(blob, name) {
  const a = document.createElement("a");
  a.href = URL.createObjectURL(blob);
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 60_000);
}

// A number without a unit is a guess: such a work cannot be saved (docs/format.md).
const unitProblem = () => (!app.work.drawing.unit && app.work.dimensions.some((d) => d.value !== null && d.unit === null) ? "First say in step 1 whether the drawing is in millimeters or inches." : null);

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
  const wrong = scaleProblem(drawing) ?? unitProblem();
  $("summary").textContent = !n ? "You have not marked any dimension yet."
    : `${n} ${n === 1 ? "dimension" : "dimensions"}, ${open.length ? `${open.length} still open:` : "none of them open."}${drawing.scale ? "" : " The scale is not set, so the numbers are not checked against the drawing."}${wrong ? ` ${wrong}` : ""}${rest()}`;
  $("summary").classList.toggle("good", n > 0 && !open.length && Boolean(drawing.scale) && !wrong);
  $("open-list").replaceChildren(...open.map(({ d, i, found }) => {
    const li = document.createElement("li");
    const what = [d.value === null ? "" : `${showValue(d)} ${showTolerance(d.tolerance)}`.trim(), d.name].filter(Boolean).join(", ");
    li.textContent = `${i + 1}. ${`${KINDS[d.kind]} ${what}`.trim()}: ${found.filter((f) => f.flag !== "corrected").map((f) => f.text).join(". ")}`;
    return li;
  }));
  $("keep-name").checked = drawing.file_name !== null;
  const known = app.reading?.result.lines ?? drawing.lines;
  $("keep-lines").checked = drawing.lines !== null;
  $("keep-lines").disabled = !known;
  $("lines-note").textContent = known ? "The file holds the lines of your drawing: whoever gets it can see the part. The plugin for SolidCraft needs them to build it. Without them the file holds only the sizes and their places."
    : "This drawing has no lines that the page can write into the file (it is a picture, or holds too many, or some that are too far away or too wide), so the plugin for SolidCraft cannot build the part from it. It can still take over the sizes.";
}

export function startSave() {
  $("keep-name").onchange = () => {
    app.work.drawing.file_name = $("keep-name").checked ? [...app.file.name].slice(0, 255).join("") : null;
  };
  $("keep-lines").onchange = () => {
    const { drawing } = app.work;
    if (drawing.lines) taken = { work: app.work, lines: drawing.lines };
    // A second press puts back what the drawing says, or else what the file held.
    drawing.lines = $("keep-lines").checked ? (app.reading?.result.lines ?? (taken?.work === app.work ? taken.lines : null)) : null;
  };
  $("save-work").onclick = () => {
    if (unitProblem()) return say(`Not saved. ${unitProblem()}`, true);
    for (const d of app.work.dimensions) d.key ??= newKey(); // from an older file, or from a program
    const { text, file, left, wrong } = savable(app.work, schemas);
    if (wrong) return say(`Not saved, this is a mistake of the page: ${wrong}. Please report it.`, true);
    // Lines that no file can hold are of no use on the page either. A size that is not in the file stays here, and
    // the work then counts as not saved.
    if (!file.drawing.lines) app.work.drawing.lines = null;
    app.saved = text;
    app.untouched = null;
    download(new Blob([text], { type: "application/json" }), `${stem()}.pdf2sc.json`);
    if (!left.length) return say("Your work is saved. Keep the file together with your drawing.");
    showSave();
    return say(`Saved, but not all of it. ${left.join(" ")} This is a mistake of the page, please report it.`, true);
  };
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
