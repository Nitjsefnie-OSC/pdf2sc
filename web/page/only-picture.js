// Leaves out of a picture's file what is not the picture (#36): a camera writes into it where and when it was
// taken, a phone hangs a film behind it. The picture's own bytes are copied as they are, never drawn again.
// What stays is a list of what is known to be needed: the picture, its colors, and which way is up. The rest
// goes, known or not. BMP, AVIF and HEIC have modules of their own. Public sources: ITU-T T.81 and T.871 (JPEG),
// ICC.1 Annex B, W3C PNG specification, RFC 9649 (WebP), CompuServe GIF89a specification. Original code.

import { bmp } from "./only-bmp.js";
import { family } from "./only-boxes.js";
import { join, name, small, view, word } from "./only-parts.js";

// A segment of a JPEG that is not of the picture itself: what stays of it, or null.
function besides(marker, b) {
  if (marker === 0xe0 && word(b, 4, "JFIF\0") && b.length >= 18) {
    const plain = b.slice(0, 18); // without its small preview
    plain.set([0, 16], 2);
    plain.set([0, 0], 16);
    return plain;
  }
  if (marker === 0xe1 && word(b, 4, "Exif\0")) {
    const exif = small(b.subarray(4));
    return join([new Uint8Array([0xff, 0xe1, 0, exif.length + 2]), exif]);
  }
  const colors = (marker === 0xe2 && word(b, 4, "ICC_PROFILE\0")) || (marker === 0xee && word(b, 4, "Adobe") && b.length === 16);
  return colors ? b : null;
}

function jpeg(b) {
  const parts = [b.subarray(0, 2)];
  for (let i = 2; i + 1 < b.length;) {
    const marker = b[i + 1];
    if (b[i] !== 0xff || marker === 0xff) { i += 1; continue; }
    if (marker === 0xd9) return join([...parts, b.subarray(i, i + 2)]); // what comes behind the end is no part of it
    if (marker < 2 || (marker >= 0xd0 && marker <= 0xd8)) { i += 2; continue; }
    let end = i + 2 + b[i + 2] * 256 + b[i + 3];
    if (!(end >= i + 4 && end <= b.length)) break;
    if (marker === 0xda) { // the lines of the picture go on until the next marker
      while (end < b.length && !(b[end] === 0xff && b[end + 1] !== 0 && !(b[end + 1] >= 0xd0 && b[end + 1] <= 0xd7))) end += 1;
    }
    const own = (marker >= 0xc0 && marker <= 0xcf) || (marker >= 0xda && marker <= 0xdd);
    const kept = own ? b.subarray(i, end) : besides(marker, b.subarray(i, end));
    if (kept) parts.push(kept);
    i = end;
  }
  return join(parts);
}

function crc(b) {
  let c = -1;
  for (const x of b) {
    c ^= x;
    for (let k = 0; k < 8; k += 1) c = (c >>> 1) ^ (c & 1 ? 0xedb88320 : 0);
  }
  return ~c >>> 0;
}

const PNG = new Set(["IHDR", "PLTE", "IDAT", "IEND", "tRNS", "gAMA", "cHRM", "sRGB", "iCCP", "sBIT", "cICP", "mDCV", "cLLI", "bKGD", "acTL", "fcTL", "fdAT"]);

function png(b) {
  const parts = [b.subarray(0, 8)];
  for (let i = 8; i + 12 <= b.length;) {
    const [type, end] = [name(b, i + 4), i + 12 + view(b).getUint32(i)];
    if (PNG.has(type)) parts.push(b.subarray(i, end)); // also one that is cut short: the browser shows what is there
    if (type === "eXIf" && end <= b.length) {
      const body = join([b.subarray(i + 4, i + 8), small(b.subarray(i + 8, end - 4))]);
      const [size, sum] = [new Uint8Array(4), new Uint8Array(4)];
      view(size).setUint32(0, body.length - 4);
      view(sum).setUint32(0, crc(body));
      parts.push(size, body, sum);
    }
    if (type === "IEND") break;
    i = end;
  }
  return join(parts);
}

const WEBP = new Set(["VP8 ", "VP8L", "ALPH", "ANIM", "ICCP"]);

function chunks(b, from, to) {
  const parts = [];
  const put = (type, body) => {
    const head = Uint8Array.from(`${type}    `, (c) => c.charCodeAt(0));
    view(head).setUint32(4, body.length, true);
    parts.push(head, body, new Uint8Array(body.length % 2));
  };
  for (let i = from; i + 8 <= to;) {
    const [type, size] = [name(b, i), view(b).getUint32(i + 4, true)];
    const body = b.subarray(i + 8, Math.min(to, i + 8 + size));
    if (WEBP.has(type)) put(type, body);
    if (type === "EXIF") put(type, small(body));
    if (type === "ANMF") put(type, join([body.subarray(0, 16), ...chunks(body, 16, body.length)]));
    if (type === "VP8X") put(type, body.slice(0, 10).map((x, k) => (k ? x : x & ~4))); // 4: "has XMP"
    i += 8 + size + (size % 2);
  }
  return parts;
}

function webp(b) {
  const all = join([b.subarray(0, 12), ...chunks(b, 12, Math.min(b.length, 8 + view(b).getUint32(4, true)))]);
  view(all).setUint32(4, all.length - 8, true);
  return all;
}

function gif(b) {
  const table = (flags) => (flags & 0x80 ? 3 * 2 ** ((flags & 7) + 1) : 0);
  let i = 13 + table(b[10]);
  const parts = [b.subarray(0, i)];
  while (i < b.length) {
    const from = i;
    const picture = b[i] === 0x2c;
    if (!picture && b[i] !== 0x21) return join([...parts, b.subarray(i, b[i] === 0x3b ? i + 1 : i)]);
    const kept = picture || b[i + 1] === 0xf9 || (b[i + 1] === 0xff && (word(b, i + 3, "NETSCAPE2.0") || word(b, i + 3, "ANIMEXTS1.0")));
    i += picture ? 11 + table(b[i + 9]) : 2;
    while (b[i]) i += b[i] + 1;
    i += 1;
    if (kept) parts.push(b.subarray(from, i));
  }
  return join(parts);
}

const CLEAN = { jpeg, png, webp, gif, bmp, avif: family, heic: family };

// The bytes of the same picture without the rest. The given bytes stay as they are.
export function onlyPicture(kind, bytes) {
  try {
    return CLEAN[kind](bytes); // a kind that is not known here ends as an error too
  } catch (e) {
    throw new Error("The page cannot leave out what the camera wrote into this picture.", { cause: e });
  }
}
