// What the page and the library say about the whole sheet: the general tolerance, the title block, the lines without a number and
// the numbers of an inspection plan. sizes.mjs takes it. Original code, no packages.

const near = (a, b) => Math.abs(a - b) < 1e-9 * Math.max(1, Math.abs(a));
const rule = (r) => `${r.for} ${r.places ?? "any"} ${r.upper} ${r.lower}`;
const sameRules = (a, b) => a.length === b.length && a.every((r, i) => r.for === b[i].for && r.places === b[i].places && near(r.upper, b[i].upper) && near(r.lower, b[i].lower));
const shown = (value) => (value === null || value === undefined || value === "" ? "none" : typeof value === "string" ? value : JSON.stringify(value));

function general(page, rust, add, never) {
  const say = (what, a, b, same = shown(a) === shown(b)) => { if (!same) add("the general tolerance", `${what} ${shown(a)}, not ${shown(b)}`); };
  say("state", rust.state, page.state);
  say("text", rust.text, page.text);
  say("rules", rust.rules.map(rule), page.rules.map(rule), sameRules(rust.rules, page.rules));
  say("standard", rust.standard, page.standard);
  say("unit", rust.unit, page.unit);
  if (page.state === "read") say("place", rust.place, page.place);
  say("a part only", rust.part, Boolean(page.left));
  say("angles", rust.angles, page.angles);
  const asked = (list) => list.map((d) => `${d.why}: ${d.text}${d.use ? ` = ${d.use.standard ?? d.use.rules.map(rule).join("; ")}` : ""}`);
  say("asks", asked(rust.doubts), asked(page.doubts));
  if (rust.state !== "read") return;
  if (page.state !== "read") never.push(`the general tolerance: it is sure of ${rust.text}, and the page is not`);
  else if (!sameRules(rust.rules, page.rules) || rust.standard !== page.standard) never.push(`the general tolerance: it is sure of ${shown(rust.standard ?? rust.rules.map(rule))}, not of ${shown(page.standard ?? page.rules.map(rule))}`);
}

function title(page, rust, add, never) {
  for (const [field, { text, others, says }] of Object.entries(page)) {
    const got = rust[field];
    if (got.text !== text) add(`the ${field}`, `${shown(got.text)}, not ${shown(text)}`);
    if (got.text !== null && got.text !== text) never.push(`the ${field}: it is sure of ${got.text}`);
    if (shown(got.others) !== shown(others)) add(`the ${field}`, `offers ${shown(got.others)}, not ${shown(others)}`);
    if (got.says !== says) add(`the ${field}`, `says ${shown(got.says)}, not ${shown(says)}`);
  }
}

// `add(what, text)`: a difference; `never`: what is never allowed.
export function compareSheets(page, rust, add, never) {
  general(page.general, rust.general, add, never);
  title(page.title, rust.title, add, never);
  const plan = Number(page.tell.join(" ").match(/The numbers 1 to (\d+) stand in circles/)?.[1] ?? 0);
  if ((rust.plan ?? 0) !== plan) add("the sheet", `plan ${rust.plan}, not ${plan || null}`);
  // The page keeps a thin box around each line; its middle is that of the line.
  const middle = (points) => [0, 1].map((i) => points.reduce((n, p) => n + p[i], 0) / points.length);
  const left = rust.bare.map(middle);
  const at = (p) => p.map(Math.round).join(",");
  for (const p of page.others.filter((o) => o.why === "line").map((o) => middle(o.box))) {
    const i = left.findIndex((q) => Math.hypot(p[0] - q[0], p[1] - q[1]) < 0.5);
    if (i < 0) add(`a line without a number at ${at(p)}`, "only the page has it");
    else left.splice(i, 1);
  }
  for (const p of left) add(`a line without a number at ${at(p)}`, "only the library has it");
}
