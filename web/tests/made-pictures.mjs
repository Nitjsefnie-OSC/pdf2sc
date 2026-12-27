// Makes the pictures of a made-up plate for pictures.mjs while the tests run (#29): GIF after the GIF89a
// specification, BMP after Microsoft's documentation of BITMAPINFOHEADER, WebP headers after RFC 9649,
// boxes after ISO/IEC 14496-12. Original code, no packages.

// The rows of a gray PNG of the plate: a frame 20 pixels from each side, 4 pixels wide.
export function frame(width, height, shade) {
  const rows = Buffer.alloc((width + 1) * height);
  for (let y = 0; y < height; y += 1) {
    for (let x = 0; x < width; x += 1) {
      const off = Math.min(x + 0.5, y + 0.5, width - x - 0.5, height - y - 0.5) - 20;
      rows[y * (width + 1) + x + 1] = shade(Math.abs(off) < 2);
    }
  }
  return rows;
}
const dots = (width, height, shade) => frame(width, height, shade).filter((_, i) => i % (width + 1));

// A GIF with so many pictures, the second one all dark; with 0 it only says its size. Codes of 8 bits, and
// a clear code (128) before they would need 9.
export function gif(width, height, count) {
  const u16 = (...n) => Buffer.concat(n.map((x) => Buffer.from([x & 255, x >> 8])));
  const colors = Buffer.alloc(3 * 128);
  colors.fill(255, 0, 3);
  const parts = [Buffer.from("GIF89a"), u16(width, height), Buffer.from([0xf6, 0, 0]), colors];
  for (let n = 0; n < count; n += 1) {
    const pixels = dots(width, height, (dark) => (dark || n ? 1 : 0));
    const codes = [];
    for (let i = 0; i < pixels.length; i += 100) codes.push(128, ...pixels.subarray(i, i + 100));
    codes.push(129);
    parts.push(Buffer.from([0x21, 0xf9, 4, 0, 50, 0, 0, 0, 0x2c]), u16(0, 0, width, height), Buffer.from([0, 7]));
    for (let i = 0; i < codes.length; i += 255) parts.push(Buffer.from([Math.min(255, codes.length - i), ...codes.slice(i, i + 255)]));
    parts.push(Buffer.from([0]));
  }
  return Buffer.concat([...parts, Buffer.from([0x3b])]);
}

// A BMP of 24 bits, from the lowest row up; `says`: another size in its header.
export function bmp(width, height, says = [width, height]) {
  const line = Math.ceil((width * 3) / 4) * 4;
  const head = Buffer.alloc(54);
  head.write("BM");
  head.writeUInt32LE(54 + line * height, 2);
  head.writeUInt32LE(54, 10);
  head.writeUInt32LE(40, 14);
  head.writeInt32LE(says[0], 18);
  head.writeInt32LE(says[1], 22);
  head.writeUInt16LE(1, 26);
  head.writeUInt16LE(24, 28);
  const pixels = dots(width, height, (dark) => (dark ? 0 : 255));
  const body = Buffer.alloc(line * height);
  for (let y = 0; y < height; y += 1) {
    for (let x = 0; x < width * 3; x += 1) body[y * line + x] = pixels[y * width + Math.floor(x / 3)];
  }
  return Buffer.concat([head, body]);
}

// The first header of a WebP file that says this size, and nothing after it.
export function webpHead(width, height) {
  const head = Buffer.alloc(30);
  head.write("RIFF");
  head.writeUInt32LE(22, 4);
  head.write("WEBPVP8X", 8);
  head.writeUInt32LE(10, 16);
  head.writeUIntLE(width - 1, 24, 3);
  head.writeUIntLE(height - 1, 27, 3);
  return head;
}

// A box: its name, then texts, numbers of 4 bytes, and other boxes.
export function box(name, ...inside) {
  const body = Buffer.concat(inside.map((x) => {
    if (typeof x !== "number") return Buffer.from(x);
    const n = Buffer.alloc(4);
    n.writeUInt32BE(x);
    return n;
  }));
  const head = Buffer.alloc(8);
  head.writeUInt32BE(body.length + 8);
  head.write(name, 4);
  return Buffer.concat([head, body]);
}

// The same plate, 240 x 160, drawn by us and saved as AVIF: Chrome opens this kind and cannot write it.
export const AVIF = Buffer.from("AAAAHGZ0eXBhdmlmAAAAAG1pZjFhdmlmbWlhZgAAAXBtZXRhAAAAAAAAACFoZGxyAAAAAAAAAABwaWN0AAAAAAAAAAAAAAAAAAAAADRpbG9jAAAAAERAAAIAAQAAAAABlAABAAAAAAAAAJUAAgAAAAACKQABAAAAAAAAACkAAAA4aWluZgAAAAAAAgAAABVpbmZlAgAAAAABAABhdjAxAAAAABVpbmZlAgAAAAACAABhdjAxAAAAAA5waXRtAAAAAAABAAAAr2lwcnAAAACKaXBjbwAAAAxhdjFDgUBsAAAAABRpc3BlAAAAAAAAAPAAAACgAAAAEHBpeGkAAAAAAwwMDAAAAAxhdjFDgUB8AAAAAA5waXhpAAAAAAEMAAAAOGF1eEMAAAAAdXJuOm1wZWc6bXBlZ0I6Y2ljcDpzeXN0ZW1zOmF1eGlsaWFyeTphbHBoYQAAAAAdaXBtYQAAAAAAAAACAAEDgQIDAAIEhAIFhgAAABppcmVmAAAAAAAAAA5hdXhsAAIAAQABAAAAxm1kYXQSAAoKWB3759rQENBuEDKEAUSseHheHPPPPChQCNsqLcaqL0EmqbHIkh4XYHA0HiyK1z+i+WrbcvCccxzQE6LYuLxbLiXb0HPYaSgenhRy8M85DzcnkO+n9dYe3L5B/vsHpoN8tVQ7KqveW86a/hWxVVpWXPq+NqZqzRL26QlgTRs0Qr51uuueh7y882U0mHqpIgTJgBIACgZYHfvn2OoyHRJgFVRAthjTG+e06hFF4epQEadVxe+Aatc6DOwK", "base64");
