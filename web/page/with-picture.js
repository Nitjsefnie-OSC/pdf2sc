// The saved work together with its picture, in one file (#29, docs/format.md): a pasted screenshot is in no
// other file. Inside is the file of dimensions as it is, and beside it the picture without what a camera wrote
// into its file (#36). Base64: RFC 4648. Original code.

import { MAX_BYTES, newest, problems, read, write } from "./check.js";
import { LIMITS } from "./engine.js";
import { onlyPicture } from "./only-picture.js";
import { kindOf } from "./pictures.js";
import schemas from "./schema.js";

const MOST = Math.ceil((LIMITS.bytes * 4) / 3) + MAX_BYTES + 1024;

const base64 = (blob) => new Promise((ok, fail) => {
  const reader = new FileReader();
  reader.onload = () => ok(reader.result.slice(reader.result.indexOf(",") + 1));
  reader.onerror = () => fail(reader.error);
  reader.readAsDataURL(blob);
});

const hash = async (bytes) => [...new Uint8Array(await crypto.subtle.digest("SHA-256", bytes))].map((x) => x.toString(16).padStart(2, "0")).join("");

// The person's work must open again: the browser shows what is left, and it is as wide and as high as before.
async function shows(blob, { width, height }) {
  const picture = await createImageBitmap(blob).catch(() => null);
  const same = picture && Math.abs(picture.width - width) <= 1 && Math.abs(picture.height - height) <= 1;
  picture?.close();
  if (!same) throw new Error("The page cannot leave out what the camera wrote into this picture.");
}

// `text`: the work as check.js writes it; `drawing`: what it says about the drawing.
export async function pack(text, { blob, kind }, drawing) {
  const whole = await blob.arrayBuffer().catch(() => { throw new Error("The picture cannot be read any more. Is its file still there?"); });
  const bytes = onlyPicture(kind, new Uint8Array(whole));
  const picture = new Blob([bytes], { type: `image/${kind}` });
  const sum = await hash(bytes);
  // `sha256` in the work goes on to name the person's own file.
  const own = sum === drawing.sha256 ? "" : `"picture_sha256": "${sum}",\n`;
  if (own) await shows(picture, drawing.page);
  return new Blob(['{\n"format": "pdf2sc-work",\n"version": 1,\n"work": ', text.trimEnd(), `,\n${own}"picture": "`, await base64(picture), '"\n}\n'], { type: "application/json" });
}

function bytesOf(text) {
  try {
    return Uint8Array.from(atob(text), (c) => c.charCodeAt(0));
  } catch {
    return null;
  }
}

const wrong = (problem) => ({ problems: [problem] });

// {work, file} of such a file, or {problems}. The picture is checked like any other when it is opened.
export async function unpack(blob) {
  if (blob.size > MOST) return wrong("the file: is too large");
  let all;
  try {
    all = JSON.parse(await blob.text());
  } catch {
    return wrong("the file: is damaged, perhaps a part of it is missing");
  }
  if (all.version !== 1) return wrong("version: only version 1 of a work with its picture is known here. Reload the page to get the newest one.");
  const other = Object.keys(all).find((k) => !["format", "version", "work", "picture_sha256", "picture"].includes(k));
  if (other !== undefined) return wrong(`${other.slice(0, 40)}: is not part of this format`);
  if (typeof all.work !== "object" || !all.work) return wrong("work: is missing");
  // Before it is written again: that would make null of a number that is too large, and fail on nesting without end.
  const found = problems(all.work, schemas);
  if (found.length) return { problems: found };
  const { file, problems: more } = read(new TextEncoder().encode(write(all.work)), schemas);
  if (more) return { problems: more };
  const work = newest(file);
  const { picture_sha256: sum = null } = all;
  if (sum !== null && !(typeof sum === "string" && /^[0-9a-f]{64}$/.test(sum))) return wrong("picture_sha256: has a form that is not allowed");
  const bytes = typeof all.picture === "string" ? bytesOf(all.picture) : null;
  const kind = bytes?.length && bytes.length <= LIMITS.bytes ? kindOf(bytes) : null;
  if (!kind || kind !== work.drawing.kind) return wrong("picture: is missing or damaged");
  return { work, file: { blob: new Blob([bytes]), kind, name: work.drawing.file_name ?? `drawing.${kind}`, inside: true, sum } };
}
