// Opens and paints the drawing, in a worker of its own (#2): a PDF with pdf.js (Mozilla, Apache-2.0,
// its public API), a picture with the browser. A drawing is hostile input: when it takes too long,
// the page ends this worker (engine.js) and stays alive. No scripts of a PDF run: the part of pdf.js
// that could run them is not in the page. PNG and JPEG headers: W3C PNG specification, ITU-T T.81.
// Original code.

let limits;
let pdfjs = null;
let data = null; // of pdf.js: name -> bytes
let open = null; // {kind, bytes, doc, page, picture, task}

// pdf.js leaves out what it cannot draw and only warns. The person has to know it (AGENTS.md, no silent
// guess), so the worker listens to these warnings.
const LEFT_OUT = /Image exceeded|Image dimensions|Unable to decode|Dependent image|Invalid stream|Skipping invalid|ignoring (?:XObject|Shading|shading|pattern|errors|annotation|ExtGState|sub-stream|the rest|character|\S+ glyph)/;
let leftOut = false;
console.warn = (message) => {
  leftOut ||= LEFT_OUT.test(String(message));
};

class Plain extends Error {} // a message for the person

const canvas = (w, h) => new OffscreenCanvas(Math.max(1, Math.round(w)), Math.max(1, Math.round(h)));

class CanvasFactory {
  create(w, h) {
    const c = canvas(w, h);
    return { canvas: c, context: c.getContext("2d") };
  }
  reset(entry, w, h) {
    entry.canvas.width = w;
    entry.canvas.height = h;
  }
  destroy(entry) {
    entry.canvas.width = 0;
    entry.canvas.height = 0;
  }
}
// Color filters need a document, which a worker does not have; the drawing is painted without them.
class FilterFactory {
  addFilter() { return "none"; }
  addHCMFilter() { return "none"; }
  addAlphaFilter() { return "none"; }
  addLuminosityFilter() { return "none"; }
  addKnockoutFilter() { return "none"; }
  addHighlightHCMFilter() { return "none"; }
  destroy() {}
}
// Fonts, character maps and decoders come from the file that the page has loaded, never from the net.
class BinaryDataFactory {
  async fetch({ kind, filename }) {
    const folder = { cMapUrl: "cmaps/", standardFontDataUrl: "standard_fonts/", wasmUrl: "wasm/" }[kind];
    const found = data.get(folder + filename);
    if (!found) throw new Error(`${filename} is not in this page`);
    return found.slice();
  }
}

function unpack(buffer) {
  const n = new DataView(buffer).getUint32(0, true);
  const index = JSON.parse(new TextDecoder().decode(new Uint8Array(buffer, 4, n)));
  return new Map(Object.entries(index).map(([name, [at, length]]) => [name, new Uint8Array(buffer, 4 + n + at, length)]));
}

async function init({ scripts, engine, limits: l }) {
  limits = l;
  data = unpack(engine);
  await import(scripts.worker); // pdf.js then does its reading in this same worker
  pdfjs = await import(scripts.main);
}

async function openPdf() {
  open.doc = await pdfjs.getDocument({
    data: open.bytes,
    maxImageSize: limits.pixels,
    disableFontFace: true, // letters are drawn as shapes; no font of a file reaches the browser
    useSystemFonts: false,
    useWorkerFetch: false,
    enableXfa: false,
    disableWorkerRendering: true,
    cMapUrl: "cmaps/",
    standardFontDataUrl: "standard_fonts/",
    wasmUrl: "wasm/",
    CanvasFactory,
    FilterFactory,
    BinaryDataFactory,
    verbosity: 1, // warnings
  }).promise;
}

function pngSize(b) {
  const v = new DataView(b.buffer, b.byteOffset, b.byteLength);
  if (b.length < 33 || v.getUint32(12) !== 0x49484452) throw new Plain("This PNG picture is damaged.");
  return [v.getUint32(16), v.getUint32(20)];
}

function jpegSize(b) {
  for (let i = 2; i + 9 < b.length;) {
    if (b[i] !== 0xff) break;
    const marker = b[i + 1];
    if (marker === 0xff) { i += 1; continue; }
    const sof = marker >= 0xc0 && marker <= 0xcf && ![0xc4, 0xc8, 0xcc].includes(marker);
    if (sof) return [b[i + 7] * 256 + b[i + 8], b[i + 5] * 256 + b[i + 6]];
    i += 2 + b[i + 2] * 256 + b[i + 3];
  }
  throw new Plain("This JPEG picture is damaged.");
}

// The largest picture of w x h that stays in memory for the whole page.
const reduce = (w, h) => Math.min(1, limits.side / Math.max(w, h), Math.sqrt(limits.base / (w * h)));

async function openPicture() {
  const [w, h] = open.kind === "png" ? pngSize(open.bytes) : jpegSize(open.bytes);
  if (!w || !h) throw new Plain("This picture is damaged: it has no size.");
  if (w * h > limits.pixels) {
    throw new Plain(`This picture is too large: ${w} x ${h} pixels. The page opens up to ${Math.floor(limits.pixels / 1e6)} million pixels. Save it smaller and try again.`);
  }
  try {
    open.picture = await createImageBitmap(new Blob([open.bytes], { type: `image/${open.kind}` }));
  } catch {
    throw new Plain("This picture is damaged, or your browser cannot open it. Open it in a picture program, save it again as PNG and try that.");
  }
}

const hex = (buffer) => [...new Uint8Array(buffer)].map((x) => x.toString(16).padStart(2, "0")).join("");

async function start({ bytes, kind }) {
  open = { bytes: new Uint8Array(bytes), kind, doc: null, page: null, picture: null, task: null };
  const sha256 = hex(await crypto.subtle.digest("SHA-256", open.bytes));
  if (kind === "pdf") await openPdf();
  else await openPicture();
  const pages = open.doc?.numPages ?? 1;
  if (pages > limits.pages) {
    throw new Plain(`This PDF has ${pages} pages. The page opens up to ${limits.pages}. Save the page with your drawing as a PDF of its own and try that.`);
  }
  return { sha256, kind, pages };
}

async function paint(c, matrix) {
  const context = c.getContext("2d", { alpha: false });
  context.fillStyle = "#fff";
  context.fillRect(0, 0, c.width, c.height);
  if (open.picture) {
    context.setTransform(...matrix);
    context.imageSmoothingQuality = "high";
    context.drawImage(open.picture, 0, 0);
  } else {
    open.task?.cancel();
    const task = open.page.render({ canvas: null, canvasContext: context, viewport: open.page.getViewport({ scale: 1 }), transform: matrix });
    open.task = task;
    await task.promise.finally(() => { if (open.task === task) open.task = null; });
  }
  return c.transferToImageBitmap();
}

async function page({ number }) {
  let [width, height] = [open.picture?.width, open.picture?.height];
  let scale = open.picture ? reduce(width, height) : 0;
  if (!open.picture) {
    leftOut = false;
    open.page = await open.doc.getPage(number);
    ({ width, height } = open.page.getViewport({ scale: 1 }));
    if (!(width >= 1 && height >= 1 && width <= limits.points && height <= limits.points)) {
      throw new Plain("This page of the PDF has a size that cannot be right.");
    }
    scale = Math.min(limits.side / Math.max(width, height), Math.sqrt(limits.base / (width * height)));
  }
  const bitmap = await paint(canvas(width * scale, height * scale), [scale, 0, 0, scale, 0, 0]);
  return { width, height, unit: open.picture ? "px" : "pt", bitmap, incomplete: leftOut, sharp: !open.picture || scale < 1 };
}

// The part of the page that is on the screen, as sharp as the screen is; null when a newer one came.
async function detail({ matrix, width, height }) {
  try {
    return await paint(canvas(width, height), matrix);
  } catch (e) {
    if (e.name === "RenderingCancelledException") return null;
    throw e;
  }
}

const words = (e) => {
  if (e instanceof Plain) return e.message;
  if (e.name === "PasswordException") return "This PDF is locked with a password. Save a copy without the password and try that.";
  if (open?.kind === "pdf") return "This PDF is damaged and cannot be opened. Print it to a new PDF, or take a picture of the page, and try that.";
  return "This drawing cannot be shown here. Save it again as PNG or PDF and try that.";
};

self.onmessage = async ({ data: { id, call, args } }) => {
  try {
    const result = await { init, start, page, detail }[call](args);
    const bitmap = result instanceof ImageBitmap ? result : result?.bitmap;
    self.postMessage({ id, result }, bitmap ? [bitmap] : []);
  } catch (e) {
    self.postMessage({ id, error: words(e), cause: String(e?.message ?? e).slice(0, 200) });
  }
};
