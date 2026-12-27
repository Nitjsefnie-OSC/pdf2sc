// Leaves out of a picture's file what is not the picture (#36): a camera writes into it where and when it was
// taken, a phone hangs a film behind it. The picture's own bytes are copied as they are, never drawn again.
// What stays is a list of what is known to be needed: the picture, its colors, and which way is up. The rest
// goes, known or not. Public sources: Exif 2.32 (CIPA DC-008), ITU-T T.81 and T.871 (JPEG), ICC.1 Annex B,
// W3C PNG specification, RFC 9649 (WebP), CompuServe GIF89a specification, ISO/IEC 14496-12 and 23008-12
// (AVIF, HEIC). Original code.

const word = (b, at, s) => [...s].every((c, i) => b[at + i] === c.charCodeAt(0));
const view = (b) => new DataView(b.buffer, b.byteOffset, b.byteLength);
const name = (b, at) => String.fromCharCode(...b.subarray(at, at + 4));

function join(parts) {
  const all = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
  let at = 0;
  for (const p of parts) {
    all.set(p, at);
    at += p.length;
  }
  return all;
}

// Which way is up: the number 1 to 8 in the first table of Exif, as a browser reads it.
function turnOf(b) {
  const little = word(b, 0, "II");
  if (b.length < 14 || (!little && !word(b, 0, "MM"))) return 1;
  const v = view(b);
  const at = v.getUint32(4, little);
  const n = at + 2 <= b.length ? v.getUint16(at, little) : 0;
  for (let i = at + 2; i < at + 2 + 12 * n && i + 12 <= b.length; i += 12) {
    if (v.getUint16(i, little) !== 0x0112) continue;
    const turn = v.getUint16(i + 8, little);
    return v.getUint16(i + 2, little) === 3 && turn >= 1 && turn <= 8 ? turn : 1;
  }
  return 1;
}

// Exif with that number and nothing else.
function small(exif) {
  const head = word(exif, 0, "Exif\0") ? 6 : 0;
  const turn = turnOf(exif.subarray(head));
  return join([exif.subarray(0, head && 5), new Uint8Array(head && 1),
    new Uint8Array([0x4d, 0x4d, 0, 42, 0, 0, 0, 8, 0, 1, 0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, turn, 0, 0, 0, 0, 0, 0])]);
}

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

// The boxes between two places: {type, at, body, end}. The last one may be cut short.
function boxes(b, from, to) {
  const found = [];
  for (let at = from; at + 8 <= to;) {
    const said = view(b).getUint32(at);
    const body = at + (said === 1 ? 16 : 8);
    const size = said === 1 && body <= to ? Number(view(b).getBigUint64(at + 8)) : said;
    const end = size < body - at ? to : Math.min(to, at + size);
    found.push({ type: name(b, at + 4), at, body: Math.min(body, end), end });
    at = end;
  }
  return found;
}

// Nothing may move in these files, because they say at which byte the picture begins: what goes becomes empty.
function empty(b, { at, body, end }) {
  b.set([0x66, 0x72, 0x65, 0x65], at + 4); // "free"
  b.fill(0, body, end);
}

const TOP = new Set(["ftyp", "meta", "mdat", "moov", "moof"]);
const NOTES = new Set(["udta", "uuid", "udes", "altt", "crtt", "mdft", "xml ", "bxml", "free", "skip"]);
const WITHIN = { moov: 0, trak: 0, iprp: 0, ipco: 0 };

function sweep(b, from, to) {
  for (const x of boxes(b, from, to)) {
    if (NOTES.has(x.type) || x.type === "meta") empty(b, x); // a second "meta", of the film
    else if (x.type in WITHIN) sweep(b, x.body, x.end);
  }
}

const PICTURES = new Set(["av01", "hvc1", "hev1", "avc1", "grid", "iovl", "iden", "tmap"]);

// Empties each item that is no picture, such as Exif and XMP: "iinf" says what an item is, "iloc" where.
function items(b, inside) {
  const v = view(b);
  const get = (type) => inside.find((x) => x.type === type);
  const [names, places] = [get("iinf"), get("iloc")];
  if (!places) return;
  const kinds = new Map();
  for (const { type, body, end } of names ? boxes(b, names.body + (b[names.body] ? 8 : 6), names.end) : []) {
    if (type !== "infe" || b[body] < 2) continue;
    const long = b[body] > 2;
    if (body + (long ? 14 : 12) <= end) kinds.set(long ? v.getUint32(body + 4) : v.getUint16(body + 4), name(b, body + (long ? 10 : 8)));
  }
  let at = places.body + 4;
  const read = (size) => {
    at += size;
    if (at > places.end) throw new Error("iloc is cut short");
    return size === 8 ? Number(v.getBigUint64(at - 8)) : size === 4 ? v.getUint32(at - 4) : size === 2 ? v.getUint16(at - 2) : 0;
  };
  const version = b[places.body];
  const sizes = read(2);
  const [offset, length, base, index] = [sizes >> 12, (sizes >> 8) & 15, (sizes >> 4) & 15, version ? sizes & 15 : 0];
  if ([offset, length, base, index].some((n) => ![0, 4, 8].includes(n))) throw new Error("iloc has other sizes");
  for (let left = read(version < 2 ? 2 : 4); left > 0; left -= 1) {
    const kind = kinds.get(read(version < 2 ? 2 : 4));
    const method = version ? read(2) & 15 : 0;
    read(2);
    const start = read(base) + (method === 1 ? get("idat")?.body ?? NaN : 0);
    const count = read(2);
    if (count && !length) throw new Error("iloc does not say how long an item is");
    for (let n = 0; n < count; n += 1) {
      read(index);
      const from = start + read(offset);
      const to = from + read(length);
      if (PICTURES.has(kind)) continue;
      if (method > 1 || !(to <= b.length)) throw new Error("an item is somewhere else");
      // Exif begins with the 4 bytes that say where its table begins.
      const exif = kind === "Exif" && count === 1 && to - from >= 30 ? small(b.subarray(from + 4 + v.getUint32(from), to)) : null;
      b.fill(0, from, to);
      if (exif?.length === 26) b.set(exif, from + 4);
    }
  }
}

function family(bytes) {
  const b = bytes.slice();
  const top = boxes(b, 0, b.length);
  for (const x of top) {
    if (x.type !== "meta") continue;
    const inside = boxes(b, x.body + 4, x.end);
    items(b, inside);
    for (const y of inside) if (NOTES.has(y.type)) empty(b, y);
    for (const y of inside) if (y.type in WITHIN) sweep(b, y.body, y.end);
  }
  for (const x of top) {
    if (!TOP.has(x.type)) empty(b, x);
    if (x.type === "moov") sweep(b, x.body, x.end);
  }
  return b;
}

const CLEAN = { jpeg, png, webp, gif, avif: family, heic: family }; // a BMP has no place for notes

// The bytes of the same picture without the rest. The given bytes stay as they are.
export function onlyPicture(kind, bytes) {
  try {
    return CLEAN[kind]?.(bytes) ?? bytes;
  } catch (e) {
    throw new Error("The page cannot leave out what the camera wrote into this picture.", { cause: e });
  }
}
