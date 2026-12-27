// The saved work together with its picture, in one file (#29, docs/format.md): a pasted screenshot is in no
// other file. Inside is the file of dimensions as it is, and beside it the picture's own bytes. Base64:
// RFC 4648. Original code.

import { MAX_BYTES, newest, read } from "./check.js";
import { LIMITS } from "./engine.js";
import { kindOf } from "./pictures.js";
import schemas from "./schema.js";

const MOST = Math.ceil((LIMITS.bytes * 4) / 3) + MAX_BYTES + 1024;

const base64 = (blob) => new Promise((ok, fail) => {
  const reader = new FileReader();
  reader.onload = () => ok(reader.result.slice(reader.result.indexOf(",") + 1));
  reader.onerror = () => fail(new Error("The picture cannot be read any more. Is its file still there?"));
  reader.readAsDataURL(blob);
});

// `text`: the work as check.js writes it.
export async function pack(text, blob) {
  return new Blob(['{\n"format": "pdf2sc-work",\n"version": 1,\n"work": ', text.trimEnd(), ',\n"picture": "', await base64(blob), '"\n}\n'], { type: "application/json" });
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
  const other = Object.keys(all).find((k) => !["format", "version", "work", "picture"].includes(k));
  if (other !== undefined) return wrong(`${other.slice(0, 40)}: is not part of this format`);
  if (typeof all.work !== "object" || !all.work) return wrong("work: is missing");
  const { file, problems } = read(new TextEncoder().encode(JSON.stringify(all.work)), schemas);
  if (problems) return { problems };
  const work = newest(file);
  const bytes = typeof all.picture === "string" ? bytesOf(all.picture) : null;
  const kind = bytes?.length && bytes.length <= LIMITS.bytes ? kindOf(bytes) : null;
  if (!kind || kind !== work.drawing.kind) return wrong("picture: is missing or damaged");
  return { work, file: { blob: new Blob([bytes]), kind, name: work.drawing.file_name ?? `drawing.${kind}`, inside: true } };
}
