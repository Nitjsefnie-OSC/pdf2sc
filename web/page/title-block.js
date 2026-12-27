// The fields of the title block in step 2 (#56): what was read at a label is filled in and closed away with one line that
// says it; what is missing or not sure stays open, with the texts that it can be. An empty field stops nobody. Original code.

import { $, app } from "./work.js";

const FIELDS = { part_name: "name", drawing_number: "number", revision: "revision", material: "material" };

// Only into empty fields, and only what stands at its label (read-title.js).
export function fillTitle({ drawing: { title_block: block } }, { title }) {
  for (const key of Object.keys(FIELDS)) block[key] ??= title?.[key].text ?? null;
}

// The fields on another page of the same file: what the person typed goes along, what was read on the page before does not.
export function carryTitle(old, was, now) {
  const kept = Object.keys(FIELDS).map((key) => [key, old[key] !== null && old[key] !== was?.[key].text ? old[key] : now[key]]);
  return { ...now, ...Object.fromEntries(kept), scale: now.scale ?? old.scale };
}

const readAs = (key) => app.result?.title?.[key] ?? { text: null, others: [], says: null };
const isRead = (key, value) => value !== null && [readAs(key).text, ...readAs(key).others].includes(value);

function badge(key) {
  const value = app.work.drawing.title_block[key];
  $(`${key}-from`).textContent = isRead(key, value) ? "From the drawing" : "";
}

function offers(key) {
  const { others, says } = readAs(key);
  const box = $(`${key}-offers`);
  const ask = document.createElement("span");
  ask.textContent = [says && `The drawing says ${says}.`, others.length && "Not sure. On the drawing stands:"].filter(Boolean).join(" ");
  box.replaceChildren(...(ask.textContent ? [ask] : []), ...others.map((text) => {
    const b = document.createElement("button");
    b.type = "button";
    b.textContent = text;
    b.setAttribute("aria-pressed", String(app.work.drawing.title_block[key] === text));
    b.onclick = () => {
      $(key).value = text;
      app.work.drawing.title_block[key] = text;
      badge(key);
      offers(key);
      $(key).focus({ preventScroll: true });
    };
    return b;
  }));
  box.hidden = !ask.textContent;
}

// Shows the fields. They change their place only here, never while somebody types.
export function showTitle() {
  const block = app.work.drawing.title_block;
  const keys = Object.keys(FIELDS);
  const read = keys.filter((key) => isRead(key, block[key]));
  // Where nothing was found all fields stay together and closed.
  const some = read.length || keys.some((key) => readAs(key).others.length || readAs(key).says);
  for (const key of keys) {
    $(key).value = block[key] ?? "";
    badge(key);
    offers(key);
    const away = !some || block[key] !== null;
    if (away) $("scale").parentElement.before($(`${key}-field`));
    else $("title-open").append($(`${key}-field`));
  }
  $("scale").value = block.scale ?? "";
  $("title-open").hidden = !$("title-open").querySelector("input");
  $("title-summary").textContent = read.length ? `From the title block: ${read.map((key) => `${FIELDS[key]} ${block[key]}`).join(", ")}` : "What the title block says";
}

export function startTitle() {
  for (const key of [...Object.keys(FIELDS), "scale"]) {
    $(key).oninput = () => {
      app.work.drawing.title_block[key] = $(key).value.trim() || null;
      if (key !== "scale") badge(key);
    };
  }
}
