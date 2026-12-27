// A clean picture of a flat part with one outline of straight edges and its holes (#31): takes what the reader of scans has read
// (scan.js), finds the outline in the same picture, and ties each size to the edges, corners or holes that it measures. It
// decides nothing: what is sure, worked out or asked is said in flat-state.js. All places are in units of the page. Original code.

import { boxOf } from "./read-near.js";
import { outlineOf } from "./flat-edges.js";
import { unexplained } from "./flat-more.js";
import { fitsLine, measureOf, pixelsOf, sameTie, shapeOf, tieOf, tieOfSide } from "./flat-solve.js";
import { apply, distance, invert, toSegment } from "./geometry.js";
import { ALONE, UNFIT } from "./read.js";
import { cropOf } from "./scan-crop.js";
import { pieces } from "./scan-picture.js";
import { parseValue } from "./values.js";

const MOST = { corners: 60, holes: 100, sizes: 120 };
const SKIPPED = ["line", "second", "scale", "zone"]; // others that say nothing about the part, or are taken as lines below
const RAD = Math.PI / 180;

const no = (why) => ({ state: "none", why });
const middleOf = ([x0, y0, x1, y1]) => [(x0 + x1) / 2, (y0 + y1) / 2];
const full = (a) => ((a % (2 * Math.PI)) + 2 * Math.PI) % (2 * Math.PI);

// The readings of a size, the likely one first: [{text, value, seen}]. `seen`: the letters say it.
function readingsOf(s, unit) {
  const others = s.others.map((text) => ({ text, value: parseValue(text, s.kind, unit).value, seen: false }));
  const all = [{ text: s.text, value: s.value, seen: true }, ...others].filter((r) => r.value);
  return all.filter((r, i) => all.findIndex((o) => o.value === r.value) === i);
}

// Two sides of the outline and the place where they meet, as the mark of an angle: clockwise from the first to the second.
function angleMark(shape, corner, [p, q], value, cap) {
  const sideAt = (tip) => {
    const all = shape.sides.map(({ a, b }, i) => ({ i, a: shape.corners[a], b: shape.corners[b] })).map(({ i, a, b }) => {
      const long = distance(a, b);
      const off = (o) => Math.abs((b[0] - a[0]) * (o[1] - a[1]) - (b[1] - a[1]) * (o[0] - a[0])) / long;
      return { i, off: Math.max(off(tip), off(corner)), away: toSegment(tip, a, b) };
    });
    return all.filter((o) => o.off < 0.25 * cap).sort((x, y) => x.away - y.away)[0]?.i ?? null;
  };
  let [one, two] = [[p, sideAt(p)], [q, sideAt(q)]];
  if (one[1] === null || two[1] === null || one[1] === two[1]) return null;
  const turn = ([at]) => Math.atan2(at[1] - corner[1], at[0] - corner[0]);
  let sweep = full(turn(two) - turn(one));
  // Which of the two angles between these sides is meant, the number says.
  const small = Math.min(sweep, 2 * Math.PI - sweep) / RAD;
  const wide = value !== null && Math.abs(360 - small - value) < Math.abs(small - value);
  if (sweep > Math.PI !== wide) [one, two, sweep] = [two, one, 2 * Math.PI - sweep];
  return { kind: "angle", corner, sides: [one[1], two[1]], from: turn(one), sweep, radius: (distance(corner, p) + distance(corner, q)) / 2 };
}

// A number that stands at no dimension line: its edge or corner, when the number fits one near it and no other as near, or a
// hole that is as large, for equal ones are the same size. The page shows which one it took, and the person looks at it like
// at each size.
function besideOf(shape, s, at, taken, perUnit, cap) {
  if (["diameter", "radius"].includes(s.kind)) {
    const free = shape.holes.map((h, i) => ({ tie: { round: i }, mark: { kind: s.kind }, far: distance(at, h.centre) })).filter(({ tie }) => !taken.some((t) => sameTie(t, tie)));
    return free.filter(({ tie }) => fitsLine(s.value, { kind: s.kind, long: pixelsOf(shape, tie) }, perUnit)).sort((p, q) => p.far - q.far)[0] ?? null;
  }
  const near = [];
  if (s.kind === "length") shape.sides.forEach(({ a, b }, i) => {
    const tie = tieOfSide(shape, i);
    if (taken.some((t) => sameTie(t, tie))) return;
    const ends = [shape.corners[a], shape.corners[b]];
    near.push({ far: toSegment(at, ...ends), tie, mark: { kind: "length", a: ends[0], b: ends[1], beside: true } });
  });
  if (s.kind === "angle") shape.sides.forEach(({ b }, i) => {
    const corner = shape.corners[b];
    const next = (i + 1) % shape.n;
    const [before, after] = [shape.corners[shape.sides[i].a], shape.corners[shape.sides[next].b]];
    const mark = angleMark(shape, corner, [before, after], s.value, cap);
    if (mark) near.push({ far: distance(at, corner), tie: tieOf(shape, mark), mark: { ...mark, radius: Math.min(distance(at, corner), distance(corner, before), distance(corner, after)) } });
  });
  const fit = near.filter(({ tie, far }) => far < (s.kind === "angle" ? 9 : 5) * cap && fitsLine(s.value, { kind: s.kind, long: pixelsOf(shape, tie) }, perUnit)).sort((p, q) => p.far - q.far);
  return fit.length && !(fit[1]?.far < 1.5 * fit[0].far + cap / 2) ? fit[0] : null;
}

// Where a size is: {tie, mark}, both null when nobody can say it.
function placeOf(shape, s, reach, cap) {
  if (!s.points.length) return null;
  if (s.kind === "length") {
    const mark = { kind: "length", a: s.points[0], b: s.points[1] };
    return { tie: tieOf(shape, mark, reach), mark };
  }
  if (s.kind === "angle") {
    const [corner, ...tips] = s.points;
    const mark = angleMark(shape, corner, tips, s.value, cap);
    return { tie: mark && tieOf(shape, mark), mark };
  }
  return { tie: tieOf(shape, { kind: s.kind, points: s.points }, reach), mark: { kind: s.kind } };
}

// The pixels of the page for one unit of the drawing, from all sizes that fit about: more exact than one line alone.
function perUnitOf(shape, sizes, perPoint) {
  const fit = sizes.filter((s) => s.tie && s.kind !== "angle" && s.readings[0]?.seen).map((s) => ({ is: measureOf(s.kind, pixelsOf(shape, s.tie)), value: s.readings[0].value }))
    .filter(({ is, value }) => Math.abs(is * perPoint - value) < Math.max(0.015 * value, 1.5 * perPoint));
  return fit.length ? fit.reduce((n, p) => n + p.is * p.value, 0) / fit.reduce((n, p) => n + p.value ** 2, 0) : 1 / perPoint;
}

// {state: "outline", corners, holes, half, cap, perUnit, unit, reader, sizes, loose, lines}, or {state: "none", why}. `result`:
// what readScan gave, `seen`: what it kept on the way. A size: {kind, mark, tie, readings, said, words, count, tolerance, role,
// sure, hints, box, at, crop}; `loose`: texts that are in no size: {text, box, at, crop}; `lines`: what is drawn inside the
// outline and belongs to nothing.
export function readFlat(result, seen) {
  if (result.state !== "read" || !result.sizes.length) return no("no sizes");
  // The picture has to lie as it is read: a sheet that somebody turned is no clean screenshot.
  if (result.turn !== 0) return no("turned");
  const { perPoint } = result.scale;
  if (!perPoint) return no("no scale");
  if (result.sizes.length > MOST.sizes) return no("too much");
  const { grey, zoom, pic, m, cap: high } = seen;
  // Pieces of ink as small as letters that are in no text: a small hole can be one of them, also one that was taken for a letter.
  const boxes = (list) => list.map(({ box }) => boxOf(box));
  const texts = [...result.sizes, ...result.others.filter(({ why }) => why !== "line")];
  const isRead = ({ text }) => /[\dA-Z]/i.test(text ?? "") && !/^[0OQ]$/i.test(text); // a circle alone looks like these
  const outOf = (list) => (p) => {
    const [x, y] = apply(m, [(p.x0 + p.x1) / 2, (p.y0 + p.y1) / 2]).map((v) => v / zoom);
    return !list.some(([x0, y0, x1, y1]) => x > x0 - 2 && x < x1 + 2 && y > y0 - 2 && y < y1 + 2);
  };
  const small = pieces(seen.ink).list.filter((p) => Math.max(p.x1 - p.x0, p.y1 - p.y0) < 2.4 * high).filter(outOf(boxes(texts.filter(isRead))));
  const outline = outlineOf(pic, seen, high, small);
  if (outline.state !== "outline") return no(outline.why);
  if (outline.corners.length > MOST.corners || outline.holes.length > MOST.holes) return no("too much");
  const back = (p) => apply(m, p).map((v) => v / zoom);
  const by = Math.hypot(m[0], m[1]) / zoom; // of the page, for one of these pixels
  const cap = high * by;
  const corners = outline.corners.map(back);
  const holes = outline.holes.map((h) => ({ centre: back(h.centre), radius: h.radius * by }));
  const shape = shapeOf(corners, holes);
  if (!shape) return no("askew");

  const there = invert(m);
  const piece = (box, up) => {
    const [a, b] = [box.slice(0, 2), box.slice(2)].map((p) => apply(there, p.map((v) => v * zoom)));
    return cropOf(grey, m, [...a, ...b], high, up ? "up" : "level");
  };
  const reach = Math.max(3, 0.12 * cap);
  const unit = result.unit ?? "mm";
  const [notes, read] = [[], []];
  // The cross in the middle of a hole looks like a letter, and so does a small hole.
  const isMiddle = (t) => !isRead(t) && holes.some((h) => distance(h.centre, middleOf(boxOf(t.box))) < 0.2 * cap);
  for (const s of result.sizes) if (!isMiddle(s)) (s.kind === "note" ? notes : read).push(s);
  const taken = [];
  const sizes = read.map((s) => {
    const box = boxOf(s.box);
    const place = placeOf(shape, s, reach, cap);
    if (place?.tie) taken.push(place.tie);
    return {
      kind: s.kind, tie: place?.tie ?? null, mark: place?.mark ?? null, readings: readingsOf(s, unit), said: s.text,
      words: s.words, count: s.count, typical: /\bTYP/i.test(s.words ?? ""), tolerance: s.tolerance, role: s.reference ? "reference" : s.basic ? "basic" : null, sure: s.sure,
      hints: s.hints.filter((h) => h !== ALONE && h !== UNFIT), box, at: middleOf(box), crop: s.crop, joined: Boolean(place),
    };
  });
  for (const s of sizes) if (!s.joined && s.readings[0]?.seen) {
    const found = besideOf(shape, { kind: s.kind, value: s.readings[0].value }, s.at, taken, 1 / perPoint, cap);
    if (!found) continue;
    Object.assign(s, { tie: found.tie, mark: found.mark });
    taken.push(found.tie);
  }

  const loose = [...notes, ...result.others.filter(({ why }) => !SKIPPED.includes(why))].filter((t) => !isMiddle(t)).map(({ text, box }) => ({ text, box: boxOf(box) }));
  // A dimension line without a number, and what could not be read beside it.
  for (const { box: [a, b, c, d] } of result.others.filter(({ why }) => why === "line")) {
    const mark = { kind: "length", a: middleOf([...a, ...d]), b: middleOf([...b, ...c]) };
    const tie = tieOf(shape, mark, reach);
    const middle = middleOf([...mark.a, ...mark.b]);
    const text = loose.find((t) => distance(middleOf(t.box), middle) < 2 * cap);
    if (text) loose.splice(loose.indexOf(text), 1);
    const box = text?.box ?? [middle[0] - 2 * cap, middle[1] - 1.2 * cap, middle[0] + 2 * cap, middle[1] + 1.2 * cap];
    sizes.push({ kind: "length", tie, mark, readings: [], said: text?.text.replace(/^\?$/, "") || null, words: null, count: 1, typical: false, tolerance: null, role: null, sure: 0, hints: [], box, at: middle, crop: piece(box, box[3] - box[1] > 1.6 * (box[2] - box[0])) });
  }
  return {
    state: "outline", corners, holes, half: outline.half * by, cap, perUnit: perUnitOf(shape, sizes, perPoint), unit, reader: result.reader,
    sizes: sizes.map(({ joined, ...s }) => s),
    loose: loose.map((t) => ({ ...t, at: middleOf(t.box), crop: piece(t.box, t.box[3] - t.box[1] > 1.6 * (t.box[2] - t.box[0])) })),
    lines: unexplained(seen, outline, high, small.filter(outOf(boxes(texts)))).map((line) => line.map(back)),
  };
}
