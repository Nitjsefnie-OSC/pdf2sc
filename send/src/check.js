// What a sending must look like: the form, the code, and the kind of a file by its first bytes. A name or a type that
// the sender gives is never trusted; the form has no place for a file name. Original code. The first bytes of each kind
// are those that its public format description gives.

import { MAX_CONTACT, MAX_FILE, MAX_NOTE } from "./limits.js";

export const ROLES = ["drawing", "step"];
const LETTERS = "0123456789abcdefghjkmnpqrstvwxyz"; // without i, l, o and u, which are easily read wrong

export class Refused extends Error {
  constructor(status, message) {
    super(message);
    this.status = status;
  }
}

// 120 random bits. The code is the name in the bucket and the key to delete.
export function newCode() {
  return Array.from(crypto.getRandomValues(new Uint8Array(24)), (b) => LETTERS[b & 31]).join("");
}

// A code as a person types it: capitals, spaces, dashes, O for 0, I or L for 1. Else null.
export function readCode(text) {
  if (typeof text !== "string" || text.length > 100) return null;
  const code = text.toLowerCase().replace(/[\s-]/g, "").replace(/o/g, "0").replace(/[il]/g, "1");
  return /^[0-9a-hjkmnp-tv-z]{24}$/.test(code) ? code : null;
}

// What a sending can have in the bucket: the choice; the note and the way to reach the person, apart from it because only
// the maintainer reads them; the files; and the mark that the page confirmed all of it.
export const NAMES = ["record.json", "person.json", ...ROLES, "whole"];
export const keysOf = (code) => NAMES.map((name) => `sent/${code}/${name}`);

const starts = (bytes, ...signature) => signature.every((b, i) => bytes[i] === b);

// "pdf", "png", "jpg", "tiff", "step" or null, from the first 64 bytes of a file.
export function kindOf(bytes) {
  if (starts(bytes, 0x25, 0x50, 0x44, 0x46, 0x2d)) return "pdf";
  if (starts(bytes, 0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a)) return "png";
  if (starts(bytes, 0xff, 0xd8, 0xff)) return "jpg";
  if (starts(bytes, 0x49, 0x49, 0x2a, 0x00) || starts(bytes, 0x4d, 0x4d, 0x00, 0x2a)) return "tiff";
  if (/^\s*ISO-10303-21\s*;/.test(String.fromCharCode(...bytes.subarray(0, 64)))) return "step";
  return null;
}

export const fits = (role, kind) => kind !== null && (role === "step") === (kind === "step");

function text(value, most, what) {
  if (value === undefined) return "";
  if (typeof value !== "string") throw new Refused(400, `${what} must be text.`);
  const clean = value.replace(/[\u0000-\u0008\u000b-\u001f\u007f-\u009f]/g, "").trim();
  if (clean.length > most) throw new Refused(400, `${what} is longer than ${most} characters.`);
  return clean;
}

function sizes(files) {
  if (typeof files !== "object" || files === null || Array.isArray(files)) throw new Refused(400, "Choose a drawing first.");
  if (Object.keys(files).some((role) => !ROLES.includes(role))) throw new Refused(400, "Only a drawing and a STEP file can be sent.");
  if (files.drawing === undefined) throw new Refused(400, "Choose a drawing first.");
  for (const size of Object.values(files)) {
    if (!Number.isSafeInteger(size) || size < 1) throw new Refused(400, "A file is empty.");
    if (size > MAX_FILE) throw new Refused(413, "A file is larger than 25 MB.");
  }
  return { drawing: files.drawing, step: files.step ?? 0 };
}

const FIELDS = ["choice", "mayShare", "note", "contact", "files", "token"];

// The form, whole and right, or an error that says what is missing.
export function readForm(form) {
  if (typeof form !== "object" || form === null || Array.isArray(form)) throw new Refused(400, "This is not the form.");
  if (Object.keys(form).some((k) => !FIELDS.includes(k))) throw new Refused(400, "The form has a field that is not known.");
  if (form.choice !== "private" && form.choice !== "public") throw new Refused(400, "Choose first: private or public.");
  if (form.mayShare !== true) throw new Refused(400, "Say first that you may share this drawing.");
  if (typeof form.token !== "string" || !form.token || form.token.length > 2048) throw new Refused(403, "The check against robots is missing.");
  return {
    choice: form.choice,
    note: text(form.note, MAX_NOTE, "What went wrong"),
    contact: text(form.contact, MAX_CONTACT, "The way to reach you"),
    sizes: sizes(form.files),
    token: form.token,
  };
}

// One sender: an IPv4 address, or the first half of an IPv6 address, because one connection has all of the second.
export function network(ip) {
  if (!ip.includes(":")) return ip;
  const [head, tail] = ip.toLowerCase().split("::");
  const left = head ? head.split(":") : [];
  const right = tail ? tail.split(":") : [];
  const gap = tail === undefined ? 0 : Math.max(0, 8 - left.length - right.length);
  return [...left, ...Array(gap).fill("0"), ...right].slice(0, 4).map((x) => x.replace(/^0+(?=.)/, "")).join(":");
}
