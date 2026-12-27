// What the modules that clean a picture's file share (#36): bytes, and the small Exif that says only which way is up.
// Public source: Exif 2.32 (CIPA DC-008). Original code.

export const word = (b, at, s) => [...s].every((c, i) => b[at + i] === c.charCodeAt(0));
export const view = (b) => new DataView(b.buffer, b.byteOffset, b.byteLength);
export const name = (b, at) => String.fromCharCode(...b.subarray(at, at + 4));

export function join(parts) {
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
export function small(exif) {
  const head = word(exif, 0, "Exif\0") ? 6 : 0;
  const turn = turnOf(exif.subarray(head));
  return join([exif.subarray(0, head && 5), new Uint8Array(head && 1),
    new Uint8Array([0x4d, 0x4d, 0, 42, 0, 0, 0, 8, 0, 1, 0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, turn, 0, 0, 0, 0, 0, 0])]);
}
