// Made-up photos for camera.mjs and only-picture.mjs (#36): pictures of our own that get what a camera or a
// phone writes beside them. The place in them is invented. After Exif 2.32 (CIPA DC-008), ITU-T T.81, the W3C
// PNG specification, RFC 9649, GIF89a, ISO/IEC 23008-12. Original code, no packages.

import { chunk } from "./files.mjs";
import { AVIF, box } from "./made-pictures.mjs";

export const PLACE = "PLACE 12.3456 N 65.4321 E";
const u16 = (n) => Buffer.from([n >> 8, n & 255]);
const u32 = (n) => Buffer.concat([u16(n >>> 16), u16(n & 0xffff)]);
const cat = (...parts) => Buffer.concat(parts.map((p) => (typeof p === "string" ? Buffer.from(p, "latin1") : p)));

// Which way is up, a text, and a latitude of 12 degrees 34 minutes 56 seconds.
export function exif(turn) {
  const entry = (tag, type, count, value) => cat(u16(tag), u16(type), u32(count), value);
  const text = `${PLACE}\0`;
  const gps = 50 + text.length;
  return cat("MM\0*", u32(8), u16(3), entry(0x010e, 2, text.length, u32(50)), entry(0x0112, 3, 1, cat(u16(turn), u16(0))), entry(0x8825, 4, 1, u32(gps)), u32(0), text,
    u16(1), entry(2, 5, 3, u32(gps + 18)), u32(0), ...[12, 1, 34, 1, 56, 1].map(u32));
}
// All that is left of it: only which way is up.
export const small = (turn) => cat("MM\0*", u32(8), u16(1), u16(0x0112), u16(3), u32(1), u16(turn), u16(0), u32(0));

const xmp = `<x:xmpmeta><exif:GPSLatitude>${PLACE}</exif:GPSLatitude></x:xmpmeta>`;
const segment = (marker, ...data) => cat(Buffer.from([0xff, marker]), u16(cat(...data).length + 2), ...data);

export function jpeg(plain, turn) {
  const notes = [segment(0xe1, "Exif\0\0", exif(turn)), segment(0xe1, "http://ns.adobe.com/xap/1.0/\0", xmp), segment(0xed, "Photoshop 3.0\0", PLACE), segment(0xe2, "MPF\0", PLACE), segment(0xe5, PLACE), segment(0xfe, PLACE)];
  // Phones put a film or a second picture behind the end.
  return cat(plain.subarray(0, 2), ...notes, plain.subarray(2), "ftypmp42", PLACE);
}

export function pngPhoto(plain, turn) {
  const notes = [chunk("eXIf", exif(turn)), chunk("tEXt", cat("Comment\0", PLACE)), chunk("iTXt", cat("XML:com.adobe.xmp\0\0\0\0\0", xmp)), chunk("zTXt", cat("Raw profile type exif\0\0", PLACE)), chunk("tIME", Buffer.from([7, 234, 12, 26, 1, 2, 3])), chunk("prVt", cat(PLACE))];
  return cat(plain.subarray(0, 33), ...notes, plain.subarray(33), PLACE);
}

function riff(name, data) {
  const size = Buffer.alloc(4);
  size.writeUInt32LE(data.length);
  return cat(name, size, data, Buffer.alloc(data.length % 2));
}
export function webp(plain, turn, width, height) {
  const head = Buffer.alloc(10);
  head[0] = 0x0c; // Exif and XMP
  head.writeUIntLE(width - 1, 4, 3);
  head.writeUIntLE(height - 1, 7, 3);
  const at = plain.toString("latin1", 12, 16) === "VP8X" ? 30 : 12;
  return cat(riff("RIFF", cat("WEBP", riff("VP8X", head), plain.subarray(at), riff("EXIF", exif(turn)), riff("XMP ", cat(xmp)), riff("note", cat(PLACE)))), PLACE);
}

export function gifPhoto(plain) {
  const block = (label, ...data) => cat(Buffer.from([0x21, label]), ...data.flatMap((d) => [Buffer.from([d.length]), d]), Buffer.from([0]));
  const at = 13 + 3 * 128;
  return cat(plain.subarray(0, at), block(0xfe, PLACE), block(0xff, "XMP DataXMP", PLACE), block(0xff, "NETSCAPE2.0", "\x01\0\0"), plain.subarray(at), PLACE);
}

// The made-up AVIF once more, lying on its side ("irot"), with Exif in "mdat", XMP in "idat", and boxes of a
// phone. `kind`: with "heic" the same boxes say that they hold a HEIC picture.
export const PIXELS = AVIF.subarray(0x194, 0x194 + 0x95);
export function heif(kind = "avif") {
  const type = kind === "avif" ? "av01" : "hvc1";
  const setup = AVIF.subarray(AVIF.indexOf("av1C") - 4, AVIF.indexOf("av1C") + 8);
  const [light, note] = [cat(u32(0), exif(6)), cat(xmp)];
  const infe = (id, name, more = "") => box("infe", u32(0x02000000), u16(id), u16(0), name, "\0", more);
  const places = (first) => [[1, 0, first, PIXELS.length], [2, 0, first + PIXELS.length, light.length], [3, 1, 0, note.length]]
    .map(([id, method, at, size]) => cat(u16(id), u16(method), u16(0), u16(1), u32(at), u32(size)));
  const meta = (first) => box("meta", 0, box("hdlr", 0, 0, "pict", Buffer.alloc(13)), box("pitm", 0, u16(1)),
    box("iinf", 0, u16(3), infe(1, type), infe(2, "Exif"), infe(3, "mime", "application/rdf+xml\0")),
    box("iloc", u32(0x01000000), u16(0x4400), u16(3), ...places(first)),
    box("iprp", box("ipco", setup, box("ispe", 0, 240, 160), box("pixi", 0, Buffer.from([3, 12, 12, 12])), box("irot", Buffer.from([1])), box("udes", 0, `en\0${PLACE}\0\0\0`)),
      box("ipma", 0, 1, u16(1), Buffer.from([4, 0x81, 2, 3, 0x84]))),
    box("idat", note));
  const head = box("ftyp", kind, 0, "mif1", kind);
  const first = head.length + meta(0).length + 8;
  return cat(head, meta(first), box("mdat", PIXELS, light), box("mpvd", PLACE), box("uuid", Buffer.alloc(16), PLACE));
}
