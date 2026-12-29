// The drawing on the screen (#2): zoom, move, set and drag points, with a mouse, fingers or keys. All
// points are kept in the coordinates of the page as the file shows it, so that a mark stays in its
// place however the page is zoomed or turned. Original code; browser APIs only.

import { apply, distance, invert, turnedSize, viewMatrix } from "./geometry.js";
import { extent, gripsOf } from "./grips.js";
import { drawCross, drawMarks, drawPoints, drawSpot, numbers, pick, showGrips } from "./paint.js";

const REACH = 22; // pixels: half of a finger's 44
const STEP = 10;
const NEAR = 120; // pixels: a mark that is moved is at least so large

export class Stage {
  // `on`: tap(point), pick(id or null), move(grip, point, points before), cancel(), back(), detail(matrix, w, h),
  // point(where the next press would be on the screen, or null; the points that are set), signs(what is drawn: legend.js).
  constructor(canvas, on) {
    Object.assign(this, { canvas, on, page: null, work: null, sharp: null, cursor: null, pointer: null, mouse: null, loupe: null });
    Object.assign(this, { points: [], kind: null, tool: false, chosen: null, places: null, avoid: [], reading: null, spot: null, down: new Map(), drag: null });
    Object.assign(this, { moving: false, grip: null }); // does the mark show its grips; the one that the keys move, or null
    this.context = canvas.getContext("2d");
    new ResizeObserver(() => this.resize()).observe(canvas);
    canvas.addEventListener("pointerdown", (e) => this.press(e));
    canvas.addEventListener("pointermove", (e) => this.slide(e));
    for (const end of ["pointerup", "pointercancel"]) canvas.addEventListener(end, (e) => this.release(e));
    // After a tap the browser sends a click of its own to what is then under the finger. The drawing has done all that the
    // tap is for, and the page may have moved: that click would press what has just appeared there, such as an offer.
    canvas.addEventListener("touchend", (e) => { if (e.cancelable) e.preventDefault(); }, { passive: false });
    canvas.addEventListener("pointerleave", () => this.set({ pointer: null }));
    canvas.addEventListener("wheel", (e) => {
      e.preventDefault();
      const lines = e.deltaMode ? 30 : 1;
      this.zoomBy(Math.exp(-Math.max(-100, Math.min(100, e.deltaY * lines)) / 300), this.where(e));
    }, { passive: false });
    canvas.addEventListener("keydown", (e) => this.key(e));
    canvas.addEventListener("blur", () => this.set({ cursor: null }));
  }

  // page: {width, height, bitmap, sharp}. The work gives the turn and the marks.
  show(page, work) {
    this.page?.bitmap.close();
    this.sharp?.bitmap.close(); // else it lies over the new page, when both are equally large
    Object.assign(this, { page, work, sharp: null, cursor: null, pointer: null, points: [], tool: false, chosen: null, spot: null });
    this.resize();
    this.fit();
  }

  set(changes) {
    Object.assign(this, changes);
    this.draw();
  }

  resize() {
    const { clientWidth: w, clientHeight: h } = this.canvas;
    if (!w || !h) return;
    const wasFit = this.zoom === this.whole;
    this.dpr = Math.min(3, globalThis.devicePixelRatio || 1);
    [this.w, this.h] = [w, h];
    [this.canvas.width, this.canvas.height] = [Math.round(w * this.dpr), Math.round(h * this.dpr)];
    if (this.page && wasFit) this.fit();
    else this.draw();
  }

  fit() {
    if (!this.page || !this.w) return;
    const [w, h] = turnedSize(this.page.width, this.page.height, this.work.drawing.turn);
    this.whole = Math.min(this.w / w, this.h / h) * 0.96;
    this.zoom = this.whole;
    this.centre = [this.page.width / 2, this.page.height / 2];
    this.draw();
  }

  matrix() {
    return viewMatrix(this.work.drawing.turn, this.zoom, this.centre, [this.w / 2, this.h / 2]);
  }

  toPage(at) {
    return apply(invert(this.matrix()), at);
  }

  onPage([x, y]) {
    return x >= 0 && y >= 0 && x <= this.page.width && y <= this.page.height;
  }

  // Keeps the page's point `from` under the place `at`.
  hold(from, at) {
    const now = this.toPage(at);
    const limit = (n, max) => Math.max(0, Math.min(max, n));
    this.centre = [limit(this.centre[0] + from[0] - now[0], this.page.width), limit(this.centre[1] + from[1] - now[1], this.page.height)];
  }

  zoomBy(factor, at = this.cursor ? apply(this.matrix(), this.cursor) : [this.w / 2, this.h / 2]) {
    if (!this.page) return;
    const from = this.toPage(at);
    this.zoom = Math.max(this.whole * 0.5, Math.min(this.whole * 60, this.zoom * factor));
    this.hold(from, at);
    this.draw();
  }

  // Brings a dimension into view, without zooming out of what the person looks at.
  reveal(points) {
    if (!points.length) return this.draw();
    const m = this.matrix();
    const seen = points.map((p) => apply(m, p)).every(([x, y]) => x > 30 && y > 30 && x < this.w - 30 && y < this.h - 30);
    if (!seen) {
      const [xs, ys] = [points.map((p) => p[0]), points.map((p) => p[1])];
      this.centre = [(Math.min(...xs) + Math.max(...xs)) / 2, (Math.min(...ys) + Math.max(...ys)) / 2];
      const long = Math.max(...points.map((p) => distance(p, this.centre))) * 2;
      this.zoom = Math.max(this.whole, Math.min(this.zoom, (Math.min(this.w, this.h) * 0.7) / (long || 1)));
    }
    return this.draw();
  }

  // Goes near enough to a small mark to move it well.
  closeUp() {
    const { centre, long } = extent(this.points, this.kind);
    if (!long || long * this.zoom >= NEAR) return this.reveal(this.points);
    Object.assign(this, { centre, zoom: Math.min(this.whole * 60, NEAR / long) });
    return this.draw();
  }

  grips() {
    if (!this.moving || this.tool) return [];
    const m = this.matrix();
    return gripsOf(m, this.points, this.kind, [this.w, this.h], numbers(m, this.places, this.avoid), this.drag?.grips);
  }

  draw() {
    if (!this.page || !this.w || this.waiting) return;
    this.waiting = requestAnimationFrame(() => {
      this.waiting = 0;
      this.paint();
    });
  }

  sheet(c, m) {
    const { width, height, bitmap } = this.page;
    c.save();
    c.transform(...m);
    c.fillStyle = "#fff";
    c.fillRect(0, 0, width, height);
    c.imageSmoothingQuality = "high";
    c.drawImage(bitmap, 0, 0, width, height);
    c.restore();
  }

  paint() {
    const [c, m] = [this.context, this.matrix()];
    c.setTransform(this.dpr, 0, 0, this.dpr, 0, 0);
    c.clearRect(0, 0, this.w, this.h);
    this.sheet(c, m);
    const key = m.join();
    if (this.sharp?.key === key) {
      c.save();
      c.beginPath();
      const { width, height } = this.page;
      for (const p of [[0, 0], [width, 0], [width, height], [0, height]]) c.lineTo(...apply(m, p));
      c.clip();
      c.drawImage(this.sharp.bitmap, 0, 0, this.w, this.h);
      c.restore();
    } else this.sharpen(m, key);
    // A chosen mark is drawn once, as it is now; the points of a new one have no mark in the work yet.
    const now = this.chosen && !this.tool && this.points.length ? { kind: this.kind, points: this.points } : null;
    const grips = this.grips();
    const marks = [];
    if (this.flat) this.labels = this.flat(c, m); // the list of a flat outline draws its own sizes
    else this.labels = drawMarks(c, m, this.work, { now, grips, seen: marks, chosen: this.chosen, room: [this.w, this.h], places: this.places, avoid: this.avoid, reading: this.reading });
    if (this.spot) drawSpot(c, m, this.spot);
    const next = this.tool ? this.cursor ?? this.pointer : null;
    if (!now) drawPoints(c, m, this.points, this.kind, next);
    showGrips(c, grips, this.canvas.matches(":focus-visible") ? this.grip : null);
    this.on.point(next && apply(m, next), this.points.map((p) => apply(m, p)));
    if (this.cursor) drawCross(c, apply(m, this.cursor));
    this.on.signs({ marks, grips: grips.length, points: now ? 0 : this.points.length, asked: this.kind === "asked", cross: Boolean(this.cursor), framed: Boolean(this.spot) });
    if (this.loupe) this.magnify(c);
    this.canvas.dataset.matrix = key; // where the page and the grips are on the screen, for the tests
    this.canvas.dataset.grips = JSON.stringify(grips);
  }

  // When the picture has been still for a moment, the part that is seen is painted as sharp as the screen.
  sharpen(m, key) {
    clearTimeout(this.later);
    if (!this.page.sharp) return;
    this.later = setTimeout(async () => {
      const page = this.page;
      const bitmap = await this.on.detail(m.map((x) => x * this.dpr), this.canvas.width, this.canvas.height);
      if (!bitmap) return;
      if (page !== this.page || this.matrix().join() !== key) return bitmap.close();
      this.sharp?.bitmap.close();
      this.sharp = { key, bitmap };
      this.draw();
    }, 250);
  }

  // A finger covers what it points at: the place, three times as large, in a corner away from it.
  magnify(c) {
    const at = apply(this.matrix(), this.loupe);
    const r = Math.min(70, this.w / 5);
    const x = at[0] < this.w / 2 ? this.w - r - 8 : r + 8;
    const m = viewMatrix(this.work.drawing.turn, this.zoom * 3, this.loupe, [x, r + 8]);
    c.save();
    c.beginPath();
    c.arc(x, r + 8, r, 0, 2 * Math.PI);
    c.fillStyle = "#888";
    c.fill();
    c.save();
    c.clip();
    this.sheet(c, m);
    drawCross(c, [x, r + 8]);
    c.restore();
    c.beginPath();
    c.arc(x, r + 8, r, 0, 2 * Math.PI);
    c.lineWidth = 3;
    c.strokeStyle = "#1b1f24";
    c.stroke();
    c.restore();
  }

  where(e) {
    const box = this.canvas.getBoundingClientRect();
    return [e.clientX - box.left - this.canvas.clientLeft, e.clientY - box.top - this.canvas.clientTop];
  }

  press(e) {
    if (!this.page || (e.pointerType === "mouse" && e.button > 1)) return;
    this.canvas.setPointerCapture?.(e.pointerId);
    const at = this.where(e);
    this.down.set(e.pointerId, at);
    this.cursor = null;
    this.follow(e, at);
    if (this.down.size === 1) {
      const m = this.matrix();
      // A grip, or the place itself that it moves. The finger keeps its distance from the place, which stays in sight.
      const places = this.tool ? this.points.map((p) => ({ at: apply(m, p) })) : this.grips();
      const near = places.map((p) => Math.min(distance(p.at, at), distance(p.grip ?? p.at, at)));
      const i = near.indexOf(Math.min(...near, REACH));
      const grips = i < 0 || this.tool ? null : places;
      const off = i < 0 ? null : [at[0] - places[i].at[0], at[1] - places[i].at[1]];
      this.drag = { from: at, moved: false, point: i, near: near[i], on: this.toPage(at), off, grips, points: this.points };
    } else if (this.drag) Object.assign(this.drag, { moved: true, point: -1, grips: null }); // two fingers never set a point
  }

  // The place under the mouse. A finger has none: it only touches where it sets a point.
  follow(e, at) {
    this.pointer = e.pointerType === "touch" ? null : this.toPage(at);
  }

  slide(e) {
    if (!this.page) return;
    // The mouse takes over from the cross of the keys when it moves; a browser also reports one that lies still.
    const mouse = e.pointerType === "touch" ? null : [e.clientX, e.clientY];
    const moved = mouse && this.mouse && distance(mouse, this.mouse) > 0;
    this.mouse = mouse;
    if (this.tool) {
      if (moved) this.cursor = null;
      this.follow(e, this.where(e));
      this.draw();
    }
    if (!this.down.has(e.pointerId) || !this.drag) return;
    const before = [...this.down.values()];
    const at = this.where(e);
    this.down.set(e.pointerId, at);
    if (this.down.size === 2) {
      const now = [...this.down.values()];
      const mid = ([a, b]) => [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
      const from = this.toPage(mid(before));
      this.zoom = Math.max(this.whole * 0.5, Math.min(this.whole * 60, (this.zoom * distance(...now)) / (distance(...before) || 1)));
      this.hold(from, mid(now));
      this.draw();
      return;
    }
    if (!this.drag.moved && distance(this.drag.from, at) < 6) return;
    this.drag.moved = true;
    if (this.drag.point >= 0) {
      const { off, point, points } = this.drag;
      const p = this.toPage([at[0] - off[0], at[1] - off[1]]);
      if (!this.onPage(p)) return;
      this.loupe = p;
      this.on.move(point, p, points);
    } else this.hold(this.drag.on, at);
    this.draw();
  }

  release(e) {
    if (!this.down.delete(e.pointerId) || !this.drag) return;
    if (this.down.size) {
      this.drag.on = this.toPage([...this.down.values()][0]); // one finger stays: go on from there
      return;
    }
    const { moved, from, point, near } = this.drag;
    Object.assign(this, { drag: null, loupe: null });
    const focus = document.activeElement;
    if (!moved && e.type === "pointerup" && (point < 0 || (this.tool && near > 8))) this.choose(from);
    // Without the browser's click a tap would leave the keys in the field where the person has typed.
    if (!moved && e.pointerType === "touch" && document.activeElement === focus) this.canvas.focus({ preventScroll: true });
    this.draw();
  }

  choose(at) {
    if (this.tool) this.on.tap(this.toPage(at));
    else this.on.pick(pick(this.work, this.matrix(), at, REACH, this.labels));
  }

  key(e) {
    if (!this.page || e.ctrlKey || e.metaKey || e.altKey) return;
    const step = e.shiftKey ? 1 : STEP;
    const way = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, -step], ArrowDown: [0, step] }[e.key];
    const act = e.key === "Enter" || e.key === " ";
    if (this.grip !== null && this.moving && !this.tool && (way || act)) this.nudge(way);
    else if (way) this.walk(way);
    else if (e.key === "+" || e.key === "=") this.zoomBy(1.25);
    else if (e.key === "-") this.zoomBy(0.8);
    else if (e.key === "0") this.fit();
    else if (e.key === "Escape") this.on.cancel();
    else if (e.key === "Backspace") this.on.back();
    else if (act && this.cursor) this.choose(apply(this.matrix(), this.cursor));
    else if (act) this.walk([0, 0]);
    else return;
    e.preventDefault();
  }

  // Moves the place of a grip by the keys, or without a way goes on to the next grip.
  nudge(way) {
    const grips = this.grips();
    if (!way) return this.set({ grip: (this.grip + 1) % grips.length });
    const { at } = grips[this.grip];
    const to = [at[0] + way[0], at[1] + way[1]];
    const p = this.toPage(to);
    if (!this.onPage(p)) return undefined;
    this.on.move(this.grip, p, this.points);
    this.keep(p, to);
    return this.draw();
  }

  // Moves the drawing when the point of the page at this place of the screen is too near to the edge.
  keep(point, at) {
    const inside = [Math.max(30, Math.min(this.w - 30, at[0])), Math.max(30, Math.min(this.h - 30, at[1]))];
    if (distance(at, inside) > 0) this.hold(point, inside);
  }

  // Moves the cross; at the edge the drawing moves instead.
  walk([dx, dy]) {
    const now = this.cursor ? apply(this.matrix(), this.cursor) : [this.w / 2, this.h / 2];
    const next = this.toPage([now[0] + dx, now[1] + dy]);
    this.cursor = [Math.max(0, Math.min(this.page.width, next[0])), Math.max(0, Math.min(this.page.height, next[1]))];
    this.keep(this.cursor, apply(this.matrix(), this.cursor));
    this.draw();
  }
}
