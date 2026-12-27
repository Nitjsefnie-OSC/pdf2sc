// Makes the test drawings and the hostile files while the tests run, so that none of them is in the
// repository (#2). PNG after the W3C specification, PDF after ISO 32000-1. Original code, no packages.

import { crc32, deflateSync } from "node:zlib";

export function chunk(type, data) {
  const out = Buffer.alloc(data.length + 12);
  out.writeUInt32BE(data.length, 0);
  out.write(type, 4, "latin1");
  data.copy(out, 8);
  out.writeUInt32BE(crc32(out.subarray(4, data.length + 8)), data.length + 8);
  return out;
}

// A gray PNG picture; with `rows` null it only says that it is so large.
export function png(width, height, rows) {
  const head = Buffer.alloc(13);
  head.writeUInt32BE(width, 0);
  head.writeUInt32BE(height, 4);
  head.set([8, 0, 0, 0, 0], 8);
  const data = rows ? deflateSync(rows, { level: 1 }) : Buffer.alloc(20);
  return Buffer.concat([Buffer.from("\x89PNG\r\n\x1a\n", "latin1"), chunk("IHDR", head), chunk("IDAT", data), chunk("IEND", Buffer.alloc(0))]);
}

// The scan of a plate that lies askew: 3 x 2 inch at 300 dots per inch, with a hole of 1 inch in its
// middle. Returns the picture and `at`, which gives the place of a point of the plate (inches from its middle).
export function scan(turn) {
  const [width, height, dpi] = [1650, 1275, 300];
  const [cos, sin] = [Math.cos((turn * Math.PI) / 180), Math.sin((turn * Math.PI) / 180)];
  const rows = Buffer.alloc((width + 1) * height);
  for (let y = 0; y < height; y += 1) {
    for (let x = 0; x < width; x += 1) {
      const [dx, dy] = [x + 0.5 - width / 2, y + 0.5 - height / 2];
      const [u, v] = [(dx * cos + dy * sin) / dpi, (-dx * sin + dy * cos) / dpi];
      const plate = Math.max(Math.abs(u) - 1.5, Math.abs(v) - 1);
      const off = Math.min(Math.abs(plate), Math.abs(Math.hypot(u, v) - 0.5)) * dpi;
      rows[y * (width + 1) + x + 1] = off < 2 ? 40 : 225 + ((x * 7 + y * 13) % 20);
    }
  }
  return { bytes: png(width, height, rows), at: (u, v) => [width / 2 + dpi * (u * cos - v * sin), height / 2 + dpi * (u * sin + v * cos)] };
}

// A PDF of these objects; the first is the catalog. A stream is [dictionary entries, bytes].
export function pdf(objects) {
  const parts = [Buffer.from("%PDF-1.7\n")];
  const places = [];
  let at = parts[0].length;
  const push = (b) => {
    parts.push(b);
    at += b.length;
  };
  objects.forEach((o, i) => {
    places.push(at);
    const body = Array.isArray(o)
      ? Buffer.concat([Buffer.from(`<< ${o[0]} /Length ${o[1].length} >>\nstream\n`), o[1], Buffer.from("\nendstream")])
      : Buffer.from(o);
    push(Buffer.concat([Buffer.from(`${i + 1} 0 obj\n`), body, Buffer.from("\nendobj\n")]));
  });
  const table = places.map((p) => `${String(p).padStart(10, "0")} 00000 n \n`).join("");
  parts.push(Buffer.from(`xref\n0 ${objects.length + 1}\n0000000000 65535 f \n${table}trailer\n<< /Size ${objects.length + 1} /Root 1 0 R >>\nstartxref\n${at}\n%%EOF\n`));
  return Buffer.concat(parts);
}

// A PDF with `count` pages that all show the same content; `boxes` gives pages a size of their own.
export function pages(count, content, { box = "0 0 600 400", boxes = [], catalog = "", page = "", resources = "", more = [] } = {}) {
  const kids = Array.from({ length: count }, (_, i) => `${4 + more.length + i} 0 R`).join(" ");
  return pdf([
    `<< /Type /Catalog /Pages 2 0 R ${catalog} >>`,
    `<< /Type /Pages /Kids [${kids}] /Count ${count} >>`,
    ["/Filter /FlateDecode", deflateSync(content)],
    ...more,
    ...Array.from({ length: count }, (_, i) => `<< /Type /Page /Parent 2 0 R /MediaBox [${boxes[i] ?? box}] /Contents 3 0 R /Resources << ${resources} >> ${page} >>`),
  ]);
}
