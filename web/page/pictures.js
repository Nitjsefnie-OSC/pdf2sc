// Which kind of picture a file is, how large it says it is, and whether it holds several (#29): from its
// bytes, before the browser unpacks it. Public sources: W3C PNG specification, ITU-T T.81 (JPEG),
// RFC 9649 (WebP), CompuServe GIF89a specification, Microsoft's documentation of BITMAPINFOHEADER,
// AOM AV1 Image File Format with the boxes of ISO/IEC 14496-12 and 23008-12 (AVIF, HEIC). Original code.

const word = (b, at, s) => [...s].every((c, i) => b[at + i] === c.charCodeAt(0));
const starts = (b, ...bytes) => bytes.every((x, i) => b[i] === x);
const view = (b) => new DataView(b.buffer, b.byteOffset, b.byteLength);

export const NAMES = { png: "PNG", jpeg: "JPEG", webp: "WebP", gif: "GIF", bmp: "BMP", avif: "AVIF", heic: "HEIC" };

// The brands in the first box of a file of the MPEG-4 family: AVIF, HEIC, or a video.
function brand(b) {
  const end = Math.min(b.length, view(b).getUint32(0), 256);
  const brands = [];
  for (let i = 8; i + 4 <= end; i += 4) if (i !== 12) brands.push(String.fromCharCode(...b.subarray(i, i + 4)));
  if (brands.some((x) => /^avi[fs]$/.test(x))) return "avif";
  return brands.some((x) => /^(?:hei[cxms]|hev[cxms]|mif1|msf1)$/.test(x)) ? "heic" : null;
}

// The kind of a picture by its first bytes, or null.
export function kindOf(b) {
  if (starts(b, 0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a)) return "png";
  if (starts(b, 0xff, 0xd8, 0xff)) return "jpeg";
  if (word(b, 0, "RIFF") && word(b, 8, "WEBP")) return "webp";
  if (word(b, 0, "GIF87a") || word(b, 0, "GIF89a")) return "gif";
  // "BM" alone could begin a text; the size of the next header is one of a few numbers.
  if (word(b, 0, "BM") && [12, 40, 52, 56, 64, 108, 124].includes(b[14]) && !b[15] && !b[16] && !b[17]) return "bmp";
  return word(b, 4, "ftyp") ? brand(b) : null;
}

// The largest of the sizes ("ispe") in the "meta" box: the others are of its tiles, or a small preview.
function boxes(b) {
  const v = view(b);
  let largest = null;
  for (let at = 0; at + 16 <= b.length;) {
    const said = v.getUint32(at);
    const size = said === 1 ? v.getUint32(at + 8) * 2 ** 32 + v.getUint32(at + 12) : said || b.length - at;
    if (size < 8) return null;
    const end = Math.min(b.length, at + size);
    if (word(b, at + 4, "meta")) {
      for (let i = at + 8; i + 16 <= end; i += 1) {
        if (!word(b, i, "ispe")) continue;
        const found = [v.getUint32(i + 8), v.getUint32(i + 12)];
        if (!largest || found[0] * found[1] > largest[0] * largest[1]) largest = found;
      }
    }
    at = end;
  }
  return largest;
}

const SIZE = {
  png(b) {
    return b.length >= 33 && word(b, 12, "IHDR") ? [view(b).getUint32(16), view(b).getUint32(20)] : null;
  },
  jpeg(b) {
    for (let i = 2; i + 9 < b.length;) {
      if (b[i] !== 0xff) break;
      const marker = b[i + 1];
      if (marker === 0xff) { i += 1; continue; }
      const sof = marker >= 0xc0 && marker <= 0xcf && ![0xc4, 0xc8, 0xcc].includes(marker);
      if (sof) return [b[i + 7] * 256 + b[i + 8], b[i + 5] * 256 + b[i + 6]];
      i += 2 + b[i + 2] * 256 + b[i + 3];
    }
    return null;
  },
  webp(b) {
    if (b.length < 30) return null;
    const v = view(b);
    const three = (at) => 1 + b[at] + b[at + 1] * 256 + b[at + 2] * 65536;
    if (word(b, 12, "VP8X")) return [three(24), three(27)];
    if (word(b, 12, "VP8L") && b[20] === 0x2f) return [1 + (v.getUint32(21, true) & 0x3fff), 1 + ((v.getUint32(21, true) >>> 14) & 0x3fff)];
    const lossy = word(b, 12, "VP8 ") && b[23] === 0x9d && b[24] === 0x01 && b[25] === 0x2a;
    return lossy ? [v.getUint16(26, true) & 0x3fff, v.getUint16(28, true) & 0x3fff] : null;
  },
  gif(b) {
    return b.length >= 14 ? [view(b).getUint16(6, true), view(b).getUint16(8, true)] : null;
  },
  bmp(b) {
    if (b.length < 26) return null;
    const v = view(b);
    // With a negative height the rows begin at the top.
    return b[14] === 12 ? [v.getUint16(18, true), v.getUint16(20, true)] : [Math.abs(v.getInt32(18, true)), Math.abs(v.getInt32(22, true))];
  },
  avif: boxes,
  heic: boxes,
};

// Goes from block to block of a GIF until a second picture begins.
function secondInGif(b) {
  const table = (flags) => (flags & 0x80 ? 3 * 2 ** ((flags & 7) + 1) : 0);
  let found = 0;
  for (let i = 13 + table(b[10]); i < b.length;) {
    if (b[i] === 0x2c) {
      found += 1;
      if (found > 1) return true;
      i += 11 + table(b[i + 9]);
    } else if (b[i] === 0x21) i += 2;
    else return false;
    while (b[i]) i += b[i] + 1;
    i += 1;
  }
  return false;
}

// Whether a PNG holds more than the picture that is shown: several of a film, or one beside the film.
function movingPng(b) {
  let count = 0;
  for (let i = 8; i + 12 <= b.length && !word(b, i + 4, "IDAT"); i += 12 + view(b).getUint32(i)) {
    if (word(b, i + 4, "acTL")) count = view(b).getUint32(i + 8) + 1;
    if (word(b, i + 4, "fcTL")) count -= 1; // the shown one is of the film
  }
  return count > 1;
}

// [width, height] as the file says it, or null when it is damaged.
export const sizeOf = (kind, b) => SIZE[kind](b);

// Whether the file is a moving picture, of which the browser shows the first one.
export function several(kind, b) {
  if (kind === "gif") return secondInGif(b);
  if (kind === "png") return movingPng(b);
  if (kind === "webp") return word(b, 12, "VP8X") && Boolean(b[20] & 2);
  return kind === "avif" && word(b, 8, "avis");
}
