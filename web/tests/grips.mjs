// A small hole stays in sight while it is chosen and while its mark is moved (#58): no grip and no tag lies over it, all
// holes that its count means are marked, and a mark is moved with the mouse, a finger and the keys.
// Usage: node web/tests/grips.mjs <built page> <folder> [chrome]. Original code, no packages.

import assert from "node:assert/strict";
import { fits, sleep, test } from "./hands.mjs";

const PLATE = new URL("../../tests/drawings/01-plate.pdf", import.meta.url).pathname;
const PHONE = { width: 390, height: 844, scale: 3, mobile: true };
const RADIUS = 12.76; // of the four holes Ø9, in points

const step2 = (h) => h.run(`document.querySelector('[data-step="2"]').click()`);
const saved = async (h) => {
  await h.click("to-3");
  const { dimensions } = await h.save();
  await step2(h);
  return dimensions.find((d) => d.count === 4);
};
// The circle through the three points of a mark.
const round = ({ points: [a, b, c] }) => {
  const [bx, by, cx, cy] = [b[0] - a[0], b[1] - a[1], c[0] - a[0], c[1] - a[1]];
  const n = 2 * (bx * cy - by * cx);
  const [x, y] = [(cy * (bx * bx + by * by) - by * (cx * cx + cy * cy)) / n, (bx * (cx * cx + cy * cy) - cx * (bx * bx + by * by)) / n];
  return { centre: [a[0] + x, a[1] + y], radius: Math.hypot(x, y) };
};
const open = async (h) => {
  await h.choose(PLATE);
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`);
  const d = await saved(h);
  return { id: d.id, ...round(d) };
};
const row = async (h, { id }) => {
  await h.run(`document.querySelector('#list [data-id="${id}"]').click()`);
  await h.still();
};
const matrix = (h) => h.run(`${h.id("view")}.dataset.matrix.split(",").map(Number)`);
const zoomOf = async (h) => Math.hypot(...(await matrix(h)).slice(0, 2));
const onView = async (h, [x, y]) => {
  const m = await matrix(h);
  return [m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]];
};
const grips = async (h) => {
  await h.still();
  return JSON.parse((await h.run(`${h.id("view")}.dataset.grips`)) ?? "null");
};

// How many pixels are brown, purple or black within `more` pixels beyond a circle of the page.
const paint = async (h, centre, more) => {
  const [x, y] = await onView(h, centre);
  const r = RADIUS * (await zoomOf(h)) + more;
  return h.run(`(() => {
    const c = ${h.id("view")}, k = c.width / c.clientWidth, r = ${r} * k, n = Math.ceil(r);
    const { data } = c.getContext("2d").getImageData(Math.round(${x} * k) - n, Math.round(${y} * k) - n, 2 * n + 1, 2 * n + 1);
    let [brown, purple, black] = [0, 0, 0];
    for (let i = 0; i <= 2 * n; i += 1) for (let j = 0; j <= 2 * n; j += 1) {
      if (Math.hypot(i - n, j - n) > r) continue;
      const [red, green, blue] = data.slice(4 * (j * (2 * n + 1) + i));
      if (red > 110 && red < 170 && green < 95 && blue < 40) brown += 1;
      if (red < 125 && green < 75 && blue > 130) purple += 1;
      if (red < 90 && green < 90 && blue < 90) black += 1;
    }
    return { brown, purple, black };
  })()`);
};
// The middles of the four holes, by the drawing itself: 15 mm from the edges of a plate of 130 x 80.
const four = async (h) => h.run(`(async () => {
  const src = document.querySelector('script[type="module"]').src.replace("app.js", "work.js");
  return ((await import(src)).app.reading.result.sizes.find((s) => s.count === 4).alike ?? []);
})()`);

await test("a chosen hole on a phone", PHONE, async (h) => {
  const hole = await open(h);
  await row(h, hole);
  await sleep(600);
  await h.picture("chosen");
  const others = await four(h);
  for (const [i, centre] of [hole.centre, ...others].entries()) {
    const inside = await paint(h, centre, -1);
    assert.equal(inside.brown + inside.purple, 0, `hole ${i}: nothing lies in it`);
    assert.ok((await paint(h, centre, 1.5)).black > 0, `hole ${i}: its own line is seen`);
    assert.ok((await paint(h, centre, 9)).brown > 0, `hole ${i}: a ring stands around it`);
    assert.equal((await paint(h, centre, 30)).purple, 0, `hole ${i}: no grips`);
  }
  assert.equal(others.length, 3);
  assert.match(await h.text("status"), /4 circles/);
  await fits(h, "chosen");
});

await test("the grips of a small hole", PHONE, async (h) => {
  const hole = await open(h);
  await row(h, hole);
  assert.deepEqual(await grips(h), [], "none before the person asks");
  await h.click("move");
  const seen = async (where) => {
    const list = await grips(h);
    assert.equal(list.length, 2, `${where}: one for the middle, one for the edge`);
    const [cx, cy] = await onView(h, hole.centre);
    const r = RADIUS * (await zoomOf(h));
    for (const { grip: [x, y] } of list) assert.ok(Math.abs(Math.hypot(x - cx, y - cy) - r) > 14, `${where}: no grip on the line of the hole`);
    const [a, b] = list.map(({ grip }) => grip);
    assert.ok(Math.hypot(a[0] - b[0], a[1] - b[1]) >= 44, `${where}: each has room for a finger`);
    return { r, away: Math.min(...[a, b].map(([x, y]) => Math.hypot(x - cx, y - cy))) };
  };
  assert.ok((await seen("near")).r >= 55, "the page zooms in");
  await h.picture("near");
  await h.click("zoom-fit");
  const { r, away } = await seen("far");
  assert.ok(r < 8 && away > r + 14, "far: the grips stand outside");
  const inside = await paint(h, hole.centre, 1.5);
  assert.ok(inside.black > 0 && inside.purple === 0, "far: the hole is seen, and nothing lies in it");
  await h.picture("far");
  await h.click("move");
  assert.deepEqual(await grips(h), [], "Done moving takes them away");
});

const about = (a, b, off, text) => assert.ok(Math.abs(a - b) <= off, `${text}: ${a}, not ${b}`);
const keep = async (h) => {
  await h.run(`${h.id("dimension")}.requestSubmit()`);
  return round(await saved(h));
};

await test("a finger moves a hole and changes its size", PHONE, async (h) => {
  const hole = await open(h);
  const drag = async ([x0, y0], dx, dy) => {
    const [left, top] = await h.run(`(() => { const c = ${h.id("view")}, b = c.getBoundingClientRect(); return [b.left + c.clientLeft, b.top + c.clientTop]; })()`);
    const [x, y] = [left + x0, top + y0];
    await h.touch("touchStart", [[x, y]]);
    for (let n = 1; n <= 4; n += 1) await h.touch("touchMove", [[x + (dx * n) / 4, y + (dy * n) / 4]]);
    await h.touch("touchEnd", []);
    await h.still();
  };
  await row(h, hole);
  await h.click("move");
  await h.still();
  let zoom = await zoomOf(h);
  await drag((await grips(h))[0].grip, 24, 12);
  const first = await keep(h);
  about(first.radius, hole.radius, 0.05, "the middle keeps the size");
  about(first.centre[0], hole.centre[0] + 24 / zoom, 0.05, "right");
  about(first.centre[1], hole.centre[1] + 12 / zoom, 0.05, "down");

  await row(h, hole);
  await h.click("move");
  await h.still();
  zoom = await zoomOf(h);
  const [middle, edge] = await grips(h);
  const way = [0, 1].map((i) => (edge.at[i] - middle.at[i]) / (first.radius * zoom));
  await drag(edge.grip, 20 * way[0], 20 * way[1]);
  const second = await keep(h);
  about(second.radius, first.radius + 20 / zoom, 0.05, "the edge changes the size");
  about(second.centre[0], first.centre[0], 0.05, "and not the middle");
});

await test("the keys move a mark", {}, async (h) => {
  const hole = await open(h);
  await row(h, hole);
  await h.run(`${h.id("move")}.focus()`);
  await h.key("Enter");
  await h.still();
  assert.equal(await h.run("document.activeElement.id"), "view");
  assert.match(await h.text("status"), /arrows/);
  const zoom = await zoomOf(h);
  await h.key("ArrowRight");
  await h.key("ArrowRight", true);
  await h.picture("keys");
  await h.key("Enter"); // the other grip
  await h.key("ArrowUp");
  await h.key("Escape");
  await h.still();
  assert.equal(await h.run("document.activeElement.id"), "move", "Escape ends the moving and loses nothing");
  assert.deepEqual(await grips(h), []);
  const now = await keep(h);
  about(now.centre[0], hole.centre[0] + 11 / zoom, 0.05, "11 pixels");
  about(now.centre[1], hole.centre[1], 0.05, "the edge does not move the middle");
  assert.ok(Math.abs(now.radius - hole.radius) > 0.05, "the arrows changed the size");
});

await test("dark, with large letters", PHONE, async (h) => {
  await h.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: "dark" }] });
  await h.run(`document.documentElement.style.fontSize = "200%"`);
  await sleep(200);
  const hole = await open(h);
  await row(h, hole);
  await fits(h, "chosen");
  await h.picture("chosen");
  await h.click("move");
  await fits(h, "moving");
  await h.picture("moving");
});

await test("a hole on a desktop", {}, async (h) => {
  const hole = await open(h);
  await row(h, hole);
  assert.equal((await paint(h, hole.centre, -2)).brown, 0);
  await h.picture("chosen");
  await h.click("move");
  assert.equal((await grips(h)).length, 2);
  await h.picture("moving");
});
