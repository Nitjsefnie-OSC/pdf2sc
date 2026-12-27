// Checks a file of dimensions (#3): first its size and form against the schema, then the rules between
// its fields (docs/format.md). The page and the command line (check.mjs) use the same check. The form
// follows the public JSON Schema specification (draft 2020-12), only the words that our schema uses.
// Original code, no packages.

export const MAX_BYTES = 2 * 1024 * 1024;
const MAX_PROBLEMS = 20;
const POINTS = { length: 2, diameter: 3, radius: 3, angle: 3, note: 1 };
const WORDS = new Set(["$schema", "$id", "title", "description", "type", "const", "enum", "properties", "required",
  "additionalProperties", "items", "minItems", "maxItems", "minLength", "maxLength", "pattern", "minimum", "maximum",
  "exclusiveMinimum"]);

const typeOf = (v) => (v === null ? "null" : Array.isArray(v) ? "array" : typeof v);
const own = (o, k) => Object.prototype.hasOwnProperty.call(o, k);
// A hostile file may hold anything: what a message quotes is short and on one line.
const show = (v) => {
  const s = typeOf(v) === "array" || typeOf(v) === "object" ? `an ${typeOf(v)}` : JSON.stringify(v);
  return s.length > 40 ? `${s.slice(0, 40)}...` : s;
};

function form(v, s, at, tell) {
  for (const word of Object.keys(s)) if (!WORDS.has(word)) throw new Error(`the checker does not know "${word}" in the schema`);
  if (own(s, "const") && v !== s.const) return tell(at, `must be ${show(s.const)}, not ${show(v)}`);
  if (s.enum && !s.enum.includes(v)) return tell(at, `must be one of ${s.enum.map(show).join(", ")}, not ${show(v)}`);
  const type = typeOf(v);
  if (s.type) {
    const types = [s.type].flat();
    const fits = types.includes(type) || (types.includes("integer") && Number.isInteger(v));
    if (!fits) return tell(at, `must be ${types.join(" or ")}, not ${show(v)}`);
  }
  if (type === "number") {
    if (!Number.isFinite(v)) return tell(at, "is too large a number");
    if (v < s.minimum) tell(at, `must be ${s.minimum} or more, not ${v}`);
    if (v <= s.exclusiveMinimum) tell(at, `must be more than ${s.exclusiveMinimum}, not ${v}`);
    if (v > s.maximum) tell(at, `must be ${s.maximum} or less, not ${v}`);
  } else if (type === "string") {
    const n = [...v].length;
    if (n < s.minLength) tell(at, "must not be empty");
    if (n > s.maxLength) tell(at, `is too long (${n} characters, at most ${s.maxLength})`);
    else if (s.pattern && !new RegExp(s.pattern, "u").test(v)) tell(at, `has a form that is not allowed: ${show(v)}`);
  } else if (type === "array") {
    if (v.length < s.minItems) tell(at, `needs ${s.minItems} entries, and has ${v.length}`);
    if (v.length > s.maxItems) return tell(at, `has too many entries (${v.length}, at most ${s.maxItems})`);
    if (s.items) v.forEach((x, i) => form(x, s.items, `${at}[${i}]`, tell));
  } else if (type === "object" && s.properties) {
    const under = (k) => (at ? `${at}.${k}` : k);
    for (const k of s.required ?? []) if (!own(v, k)) tell(under(k), "is missing");
    for (const k of Object.keys(v)) {
      if (own(s.properties, k)) form(v[k], s.properties[k], under(k), tell);
      else if (s.additionalProperties === false) tell(under(k.slice(0, 40)), "is not part of this format");
    }
  }
  return undefined;
}

function unique(list, at, tell) {
  const seen = new Set();
  list.forEach(({ id }, i) => {
    if (seen.has(id)) tell(`${at}[${i}].id`, `${show(id)} is used twice`);
    seen.add(id);
  });
  return seen;
}

// The general tolerance: what it says is in its rules or behind the name of a standard, never in both.
function common({ general_tolerance: g, unit }, tell) {
  const at = "drawing.general_tolerance";
  if (!g) return;
  if (unit === null) tell(at, "needs a unit");
  if (Boolean(g.rules.length) === (g.standard !== null)) tell(at, "needs either rules or a standard");
  const seen = new Set();
  g.rules.forEach((r, i) => {
    const one = `${at}.rules[${i}]`;
    if (r.lower > r.upper) tell(one, "the lower limit is above the upper one");
    if (r.for !== "decimals" && r.places !== null) tell(`${one}.places`, "is only for decimals");
    const key = `${r.for} ${r.places}`;
    if (seen.has(key)) tell(one, "is there twice");
    seen.add(key);
  });
}

const same = (a, b) => a[0] === b[0] && a[1] === b[1];

function onPage(points, page, at, tell) {
  points.forEach(([x, y], i) => {
    if (x < 0 || y < 0 || x > page.width || y > page.height) tell(`${at}[${i}]`, "is not on the page");
  });
}

// Since version 2: the words beside a number, and whose depth a note says.
function beside(d, at, file, tell) {
  if (d.kind === "note" && d.words !== null) tell(`${at}.words`, "must be null for a note");
  if (d.belongs_to === null) return;
  const whose = file.dimensions.find(({ id }) => id === d.belongs_to);
  if (d.about !== "depth") tell(`${at}.belongs_to`, "is only for a note about a depth");
  else if (!["diameter", "radius"].includes(whose?.kind)) tell(`${at}.belongs_to`, `there is no diameter or radius ${show(d.belongs_to)}`);
}

function dimension(d, at, file, views, tell) {
  const { page, unit } = file.drawing;
  const need = POINTS[d.kind];
  if (d.points.length === 0 && d.kind !== "note") {
    if (d.value === null && d.name === null) tell(`${at}.name`, "is needed: without points and a value nobody can tell which size is missing");
  } else if (d.points.length !== need) tell(`${at}.points`, `a ${d.kind} needs ${need}, and has ${d.points.length}`);
  onPage(d.points, page, `${at}.points`, tell);
  if (d.points.some((p, i) => d.points.slice(0, i).some((q) => same(p, q)))) tell(`${at}.points`, "two of them are the same");
  if (d.view !== null && !views.has(d.view)) tell(`${at}.view`, `there is no view ${show(d.view)}`);
  if (d.kind === "note") {
    if (d.about === null) tell(`${at}.about`, "is needed for a note");
    if (d.text === null) tell(`${at}.text`, "is needed for a note: what does it say?");
    for (const k of ["value", "unit", "tolerance"]) if (d[k] !== null) tell(`${at}.${k}`, "must be null for a note");
    if (d.role) tell(`${at}.role`, "is not for a note");
  } else {
    if (d.about !== null) tell(`${at}.about`, "is only for a note");
    if (d.value === null) {
      if (d.tolerance !== null) tell(`${at}.tolerance`, "needs a value");
    } else {
      if (d.text === null) tell(`${at}.text`, "is needed: a value without the text that it was read from is a guess");
      if (d.unit === null) tell(`${at}.unit`, "is needed: a value without a unit is a guess");
      if (d.kind === "angle" && d.value > 360) tell(`${at}.value`, "an angle has 360 degrees or less");
    }
    if (d.unit !== null && (d.kind === "angle") !== (d.unit === "degree")) tell(`${at}.unit`, `${show(d.unit)} does not fit a ${d.kind}`);
    if (d.unit !== null && d.kind !== "angle" && unit !== null && d.unit !== unit) tell(`${at}.unit`, `is ${show(d.unit)}, and the drawing is in ${show(unit)}`);
  }
  if (file.version > 1) beside(d, at, file, tell);
  if (d.tolerance && d.tolerance.lower > d.tolerance.upper) tell(`${at}.tolerance`, "the lower limit is above the upper one");
  if (d.read_by.who === "person") {
    if (d.read_by.name !== null) tell(`${at}.read_by.name`, "must be null for a person: no names of people in this file");
    if (d.confidence !== null) tell(`${at}.confidence`, "is only for a reader");
  } else if (d.read_by.name === null) tell(`${at}.read_by.name`, "is needed: which reader was it?");
}

export const MOST_LINES = 8000; // in all kinds together

function rules(file, tell) {
  const { page, scale, unit, views } = file.drawing;
  const n = (file.drawing.lines ?? []).reduce((sum, { lines, arcs }) => sum + lines.length + arcs.length, 0);
  if (n > MOST_LINES) tell("drawing.lines", `holds ${n} lines, at most ${MOST_LINES}`);
  if (unit === null && file.drawing.unit_from) tell("drawing.unit_from", "needs a unit");
  if (page.number > page.of) tell("drawing.page.number", `there is no page ${page.number} of ${page.of}`);
  if (scale) {
    if (unit === null) tell("drawing.unit", "is needed: a scale without a unit is a guess");
    if (same(scale.from, scale.to)) tell("drawing.scale", "its two points are the same");
    onPage([scale.from, scale.to], page, "drawing.scale", tell);
  }
  common(file.drawing, tell);
  const known = unique(views, "drawing.views", tell);
  views.forEach((v, i) => v.lines_up_with.forEach((l, k) => {
    const at = `drawing.views[${i}].lines_up_with[${k}].view`;
    if (l.view === v.id) tell(at, "is the view itself");
    else if (!known.has(l.view)) tell(at, `there is no view ${show(l.view)}`);
  }));
  unique(file.dimensions, "dimensions", tell);
  const keys = new Set();
  file.dimensions.forEach(({ key }, i) => {
    if (key && keys.has(key)) tell(`dimensions[${i}].key`, `${show(key)} is used twice`);
    keys.add(key);
  });
  file.dimensions.forEach((d, i) => dimension(d, `dimensions[${i}]`, file, known, tell));
}

// The same work in the newest version. What the older one did not say is null: nobody has said it.
export function newest(file) {
  if (file.version !== 1) return file;
  const { sha256, file_name, kind, page, turn, unit, scale, ...rest } = file.drawing;
  return {
    ...file,
    version: 2,
    drawing: { sha256, file_name, kind, page, turn, unit, scale, projection: null, lines: null, ...rest },
    dimensions: file.dimensions.map((d) => ({ ...d, words: null, belongs_to: null })),
  };
}

// The problems of a file that was already parsed: a list of messages, empty when it is right. `schemas`: {1, 2}.
export function problems(file, schemas) {
  const found = [];
  const tell = (at, message) => { found.push(`${at || "the file"}: ${message}`); };
  if (typeOf(file) === "object" && file.format === "pdf2sc-dimensions" && Number.isInteger(file.version) && file.version > 2) {
    return [`version: this is version ${file.version} of the format, and only versions 1 and 2 are known here. Use a newer pdf2sc.`];
  }
  form(file, schemas[file?.version === 2 ? 2 : 1], "", tell);
  if (!found.length) rules(file, tell);
  return found.length > MAX_PROBLEMS ? [...found.slice(0, MAX_PROBLEMS), `and ${found.length - MAX_PROBLEMS} more`] : found;
}

// Reads the bytes of a file: {file} when it is right, else {problems}.
export function read(bytes, schemas) {
  if (bytes.length > MAX_BYTES) return { problems: [`the file: is too large (at most ${MAX_BYTES / 1024 / 1024} MB)`] };
  let file;
  try {
    file = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
  } catch {
    return { problems: ["the file: is not JSON text; it is damaged, or it is another kind of file"] };
  }
  const found = problems(file, schemas);
  return found.length ? { problems: found } : { file };
}

export const sizeOf = (text) => new TextEncoder().encode(text).length;

// The lines of the drawing are written one kind in a row: a number on each row would make a large file of a small one.
// What would be larger than a file may be is written without rows: else nobody could open it again.
export function write(file) {
  const text = inRows(file);
  return 3 * text.length > MAX_BYTES && sizeOf(text) > MAX_BYTES ? `${JSON.stringify(file)}\n` : text;
}

function inRows(file) {
  const lines = file.drawing?.lines;
  if (!lines) return `${JSON.stringify(file, null, 1)}\n`;
  const text = JSON.stringify({ ...file, drawing: { ...file.drawing, lines: "@" } }, null, 1);
  // Inside of a text of the file the quotation marks have a backslash: this is the key itself.
  return `${text.replace('"lines": "@"', () => `"lines": [\n${lines.map((l) => `   ${JSON.stringify(l)}`).join(",\n")}\n  ]`)}\n`;
}
