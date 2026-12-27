// The views of the drawing in the form of step 2 (#2): what one can choose, and the id of what was chosen. Original code.

import { $, app } from "./work.js";

const VIEWS = { front: "Front", top: "Top", bottom: "Bottom", left: "Left side", right: "Right side", back: "Back", section: "Section", detail: "Detail", other: "Another view" };

export const nextId = (letter, list) => `${letter}${1 + Math.max(0, ...list.map(({ id }) => Number(id.match(/^[a-z](\d{1,9})$/)?.[1] ?? 0)))}`;

export function viewOf(choice) {
  const [how, what] = choice.split(":");
  if (how === "id") return what;
  if (how !== "kind") return null;
  const { views } = app.work.drawing;
  const view = { id: nextId("v", views), kind: what, name: null, box: null, lines_up_with: [] };
  views.push(view);
  return view.id;
}

export function showViews(chosen) {
  const { views } = app.work.drawing;
  const option = (value, text) => new Option(text, value, false, value === `id:${chosen}`);
  const known = views.map((v) => option(`id:${v.id}`, v.name ? `${VIEWS[v.kind]}: ${v.name}` : VIEWS[v.kind]));
  const more = Object.entries(VIEWS).filter(([k]) => !views.some((v) => v.kind === k && !v.name)).map(([k, text]) => option(`kind:${k}`, text));
  $("in-view").replaceChildren(option("", "Not said"), ...known, ...more);
}
