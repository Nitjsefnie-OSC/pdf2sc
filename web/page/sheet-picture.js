// The drawing as a picture for the design (#189): the page as the person has turned it, without marks. Above its own frame a line
// says that it does not change with the part. How large it is there: plugin/save/src/design.rs. Original code.

import { turnedSize, viewMatrix } from "./geometry.js";

const LONG = 3000; // pixels of its longer side: letters of 2 mm on an A3 sheet stay easy to read
const MOST = 16 * 1024 * 1024; // bytes of a picture that SolidCraft takes (plugin/save/src/png.rs)
const MARK = "ORIGINAL DRAWING. It does not change when you edit the part. Current sizes: Parameters.";
const COLOR = "#b3261e";

// The PNG file, in bytes. A sheet with a photo behind it can be too large as PNG: then it gets fewer pixels.
export async function drawingOf(bitmap, drawing) {
  for (let long = LONG; ; long *= 0.7) {
    const png = await pngOf(bitmap, drawing, long);
    if (png.length <= MOST) return png;
  }
}

async function pngOf(bitmap, { page, turn }, long) {
  const [w, h] = turnedSize(page.width, page.height, turn);
  const zoom = Math.min(bitmap.width / page.width, long / Math.max(w, h));
  const canvas = document.createElement("canvas");
  const c = canvas.getContext("2d");
  const wide = Math.max(1, Math.round(w * zoom));
  // The line is as wide as the sheet, but on a wide one not higher than a fortieth of it.
  c.font = "600 100px system-ui, sans-serif";
  const letters = Math.min((wide * 96) / c.measureText(MARK).width, wide / 40);
  const strip = Math.ceil(letters * 1.8);
  const high = Math.max(1, Math.round(h * zoom));
  [canvas.width, canvas.height] = [wide, high + strip];
  c.fillStyle = "#fff";
  c.fillRect(0, 0, wide, high + strip);
  c.setTransform(...viewMatrix(turn, zoom, [page.width / 2, page.height / 2], [wide / 2, strip + high / 2]));
  c.imageSmoothingQuality = "high";
  c.drawImage(bitmap, 0, 0, page.width, page.height);
  c.setTransform(1, 0, 0, 1, 0, 0);
  c.fillStyle = "#fff";
  c.fillRect(0, 0, wide, strip);
  c.fillStyle = COLOR;
  c.font = `600 ${letters}px system-ui, sans-serif`;
  c.textBaseline = "middle";
  c.fillText(MARK, wide * 0.02, strip / 2);
  const blob = await new Promise((done) => canvas.toBlob(done, "image/png"));
  if (!blob) throw new Error("Your browser cannot make a picture of this drawing.");
  return new Uint8Array(await blob.arrayBuffer());
}
