// Can the SolidCraft plugin build this drawing (#152)? The answer comes from the plugin's own rules (plugin/page), and here it
// gets its words. There are no rules here. When they did not load, or take too long, the page says that it does not know.
// Original code.

const SECONDS = 10; // an ordinary answer takes some milliseconds
let given = null; // {bytes, script}: the rules, and the address of rules-worker.js
let worker = null;
let running = null; // {call, text, picture, done, late}
const next = new Map(); // call -> its newest question, the only one that waits

export function bring(bytes, script) {
  given = bytes && script ? { bytes, script } : null;
}

function finish(answer) {
  const { done, late } = running;
  clearTimeout(late);
  running = null;
  done(answer);
  go();
}

// What went wrong once is not asked again in the same worker.
function fail() {
  worker?.terminate();
  worker = null;
  if (running) finish(null);
}

function begin() {
  const mine = new Worker(given.script);
  mine.onmessage = ({ data }) => {
    if (mine !== worker || !running) return;
    if (data === null) fail();
    else finish(typeof data === "string" ? JSON.parse(data) : { state: "saved", bytes: data });
  };
  mine.onerror = (e) => {
    e.preventDefault();
    if (mine === worker) fail();
  };
  mine.postMessage({ bytes: given.bytes });
  return mine;
}

function go() {
  const [first] = next.values();
  if (running || !first) return;
  next.delete(first.call);
  running = first;
  running.late = setTimeout(fail, SECONDS * 1000);
  worker ??= begin();
  const { call, text, picture } = running;
  worker.postMessage({ call, text, picture });
}

function ask(call, text, picture = null) {
  if (!given || !text) return Promise.resolve(null);
  next.get(call)?.done(undefined);
  return new Promise((done) => {
    next.set(call, { call, text, picture, done });
    go();
  });
}

// `text`: the file as it would be saved. Resolves to the answer (plugin/page/src/answer.rs), to null when nobody knows, and to
// undefined when a newer question took its place.
export const askRules = (text) => ask("answer", text);

// The same for the part as a SolidCraft file (#189, plugin/page/src/make.rs). `text`: {file, doubts} as JSON. What is missing for
// the part, or what it will be; and the file itself, as {state: "saved", bytes}. `picture`: the drawing as PNG, in bytes.
export const lookAt = (text) => ask("look", text);
export const makeFile = (text, picture) => ask("save", text, picture);

const PLUGIN = "The SolidCraft plugin";
const ANYWAY = "You can save all the same: in SolidCraft the sizes become parameters, and you draw the part with them.";

// {text, good, known, size}: `known` when it is an answer of the rules, `size` the number of the one to look at, from 0.
export function inWords(answer) {
  if (!answer) return { text: "The page cannot say now whether the SolidCraft plugin can build this part: its check did not run. You can save all the same. The plugin says it when you open the file." };
  const { state, open, look, assumed, rule, about, advice, sizes } = answer;
  const [are, they, stand] = open === 1 ? ["dimension is", "it", "it is right as it stands"] : ["dimensions are", "them", "they are right as they stand"];
  const still = open ? `${open} ${are} still open. ` : "";
  if (state === "open") {
    return { text: open ? `${still}When you have looked at ${they}, the page says here whether the SolidCraft plugin can build this part.` : "The SolidCraft plugin needs the sizes of the part to build it." };
  }
  if (state === "can") {
    const asks = look.length ? ` First it asks you to look at ${look.slice(0, 5).join("; ")}${look.length > 5 ? ` and ${look.length - 5} more` : ""} again.` : "";
    const takes = assumed ? " It assumes something that the drawing does not say, and tells you what before it builds." : "";
    return { known: true, good: !open && !look.length, text: `${still}${open ? `If ${stand}, the SolidCraft plugin` : PLUGIN} can build this part.${asks}${takes}` };
  }
  const where = about ? ` (${about})` : "";
  const what = advice || (sizes.length ? "Look at it again in step 2." : "");
  const cannot = open ? "As the drawing stands now, the SolidCraft plugin could not build this part" : `${PLUGIN} cannot build this part`;
  return { known: true, size: sizes[0], text: [`${still}${cannot}: ${rule}${where}.`, what, open ? "" : ANYWAY].filter(Boolean).join(" ") };
}
