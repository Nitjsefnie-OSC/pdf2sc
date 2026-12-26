// Reads the sizes of a page that comes from a CAD program (#5, #6): its texts and lines are in the file, so
// nothing is recognized and nothing is learned. Each size is joined to its dimension line or to its circle, or
// it says that it is not joined. All of it is a proposal: only a person confirms (AGENTS.md). Original code.

import { angle, distance } from "./geometry.js";
import { arrowsOf, circleAt, circlesOf, fansOf, leaderOf, onCircle, pairsOf } from "./read-lines.js";
import { assign, candidates, lengthOf, secondUnit } from "./read-join.js";
import { frames, sheetOf, wayOf } from "./read-sheet.js";
import { corners, middle, runsOf, shapesNear } from "./read-texts.js";
import { readRun, strange, unitOf } from "./read-words.js";

const READER = "pdf2sc text reader 1";
const TIGHT = 0.006; // of a length: a CAD program draws exactly
const SLIP = 0.6; // points

const round = (p) => p.map((v) => Math.round(v * 100) / 100);

// The largest group of lengths that say the same scale: {perPoint, fit, of}. perPoint: true length of a point.
function lengthsSay(done) {
  const all = [...done].filter(([i, { place }]) => !place.fan && i.main.value && !i.main.reference).map(([i, { place }]) => ({ ratio: i.main.value / lengthOf(i.main.kind, place), long: lengthOf(i.main.kind, place) }));
  let best = null;
  for (const { ratio } of all) {
    const same = all.filter((x) => Math.abs(x.ratio / ratio - 1) < 0.01 + SLIP / x.long);
    const long = same.reduce((n, x) => n + x.long, 0);
    if (!best || same.length > best.fit || (same.length === best.fit && long > best.long)) best = { perPoint: same.reduce((n, x) => n + x.ratio * x.long, 0) / long, fit: same.length, long };
  }
  return best && best.fit >= 2 && best.fit >= 0.5 * all.length ? { perPoint: best.perPoint, fit: best.fit, of: all.length } : null;
}

// Title block and lengths together: "agree", "unit" (both agree when the unit is this one), "differ",
// "lines", "words" (only one of the two says something) or "none".
export function weigh(said, unit, lines) {
  const by = (u) => ((u === "inch" ? 1 : 25.4) / 72) * (said ? said.to / said.of : 1);
  const same = (u) => Math.abs(lines.perPoint / by(u) - 1) < 0.02;
  if (!said && !lines) return { state: "none", unit };
  if (!said) return { state: "lines", unit, perPoint: lines.perPoint };
  if (!lines) return { state: "words", unit, perWords: unit && by(unit) };
  if (unit) return { state: same(unit) ? "agree" : "differ", unit, perPoint: lines.perPoint, perWords: by(unit) };
  const fits = ["mm", "inch"].filter(same);
  return fits.length ? { state: "unit", unit: fits[0], perPoint: lines.perPoint, perWords: by(fits[0]) } : { state: "differ", unit: null, perPoint: lines.perPoint, perWords: null };
}

const off = (value, length, perPoint) => Math.abs(length * perPoint - value) > Math.max(TIGHT * value, SLIP * perPoint);

// The points of a mark (docs/format.md) for a size at its place; [] when it has none on this page.
function pointsOf(kind, place, page) {
  const on = ([x, y]) => x >= 0 && y >= 0 && x <= page.width && y <= page.height;
  if (place.fan) {
    const { centre, tips } = place.fan;
    const [a, b] = place.tips ?? tips;
    return [centre, a, b].every(on) ? [centre, a, b] : [];
  }
  if (kind === "length") return place.pair && on(place.pair.p) && on(place.pair.q) ? [place.pair.p, place.pair.q] : [];
  if (place.circle) return onCircle(place.circle, place.tip ?? place.pair.p, page) ?? [];
  const { p, q } = place.pair;
  // A shaft from its side: the circle that has the dimension line as its diameter.
  return onCircle({ centre: [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2], radius: distance(p, q) / 2 }, p, page) ?? [];
}

// The two tips of a fan that make this angle, or its first two.
function sides(fan, value) {
  let best = { away: Infinity, tips: fan.tips.slice(0, 2) };
  for (const [i, a] of fan.tips.entries()) for (const b of fan.tips.slice(i + 1)) {
    const m = angle(fan.centre, a, b);
    const away = Math.min(Math.abs(m - value), Math.abs(360 - m - value));
    if (away < best.away) best = { away, tips: [a, b] };
  }
  return best;
}

// Finishes a size: its points, how sure it is, and what a person should know about it.
function finish(item, got, { perPoint, views, circles, page }) {
  const { r, main } = item;
  let { sure } = main;
  let kind = main.kind;
  let text = main.text;
  const hints = [...main.hints];
  const others = [...main.others];
  let points = [];
  let fits = null;
  const doubt = (by, hint) => {
    sure *= by;
    if (hint) hints.push(hint);
  };
  if (got) {
    const { place } = got;
    if (got.next !== null && got.next - got.score < 0.25) doubt(0.8, "Another dimension line is as near to this number.");
    if (kind === "length" && place.circle) {
      const bare = text;
      [kind, text] = ["diameter", `Ø${bare}`];
      if (!place.pair) others.push(`R${bare}`);
      doubt(place.pair ? 0.9 : 0.5, "The line leads to a circle, but no Ø or R stands before the number.");
    }
    if (place.fan && main.value) {
      const best = sides(place.fan, main.value);
      place.tips = best.tips;
      fits = best.away < 0.6;
    } else if (perPoint && main.value) {
      fits = !off(main.value, lengthOf(kind, place), perPoint);
      if (!fits && place.circle) {
        const same = circles.find((c) => distance(c.centre, place.circle.centre) < 0.5 && !off(main.value, lengthOf(kind, { circle: c }), perPoint));
        if (same) {
          Object.assign(place, { circle: same, tip: undefined, pair: place.pair ?? { p: place.tip } });
          fits = true;
          doubt(0.95, "The arrow stands at another circle with the same middle.");
        }
      }
      const view = !fits && views.find((v) => !off(main.value, lengthOf(kind, place), (perPoint * item.sheet.of * v.to) / (item.sheet.to * v.of)));
      if (view) hints.push(`It fits the scale ${view.text}, which stands beside one view.`);
    }
    points = pointsOf(kind, place, page).map(round);
    if (points.length && points.some((p, i) => points.slice(0, i).some((q) => distance(p, q) < 0.05))) points = [];
  }
  if (!points.length) doubt(0.5, "Not joined to a line of the drawing.");
  else if (fits === false) doubt(0.4, "The number does not fit the length of its line.");
  if (r.odd && !r.frame) doubt(0.7, "Something is drawn before this number that the page cannot read.");
  if (r.frame?.cells === 1) hints.push("Basic size (in a box): the exact one, its tolerance stands in a frame.");
  if (main.reference) hints.push("In brackets or marked REF: only for reference.");
  return { kind, about: null, text, value: main.value, tolerance: main.tolerance, count: main.count, others, hints, points, fits, sure: Math.round(sure * 100) / 100, reference: Boolean(main.reference) };
}

// `content`: what content.js gives. Returns {state, turn, unit, scale, sizes, others}; docs/reading.md says what each means.
export function readPage(content, page) {
  const none = (state) => ({ state, turn: 0, unit: null, scale: { state: "none" }, sizes: [], others: [] });
  if (content.tooMuch) return none("too much");
  if (!content.texts.length) return none(content.pictures > 0.3 || !content.lines.length ? "scan" : "no text");
  const near = shapesNear(content);
  const runs = runsOf(content, near);
  const way = wayOf(content.texts);
  const sheet = sheetOf({ runs, near, lines: content.lines, page, way });
  const { others } = sheet;
  const unit = unitOf(runs.map((r) => r.text).filter((t) => !/^\[/.test(t)));
  const items = [];
  for (const r of runs) {
    if (others.has(r)) continue;
    const reads = readRun(r, unit);
    if (reads) items.push({ r, reads, main: reads[0], sheet: sheet.scale ?? { of: 1, to: 1 } });
    else others.set(r, strange(r.text) ? "strange" : "note");
  }

  const second = secondUnit(items, unit);
  for (const r of second.keys()) {
    items.splice(items.findIndex((i) => i.r === r), 1);
    others.set(r, "second");
  }
  const circles = circlesOf(content.arcs);
  const found = arrowsOf(content);
  const isText = (p) => runs.some((r) => {
    const [x, y] = r.local(p);
    return x > r.x0 - r.size && x < r.x1 + r.size && y > r.low - 0.6 * r.size && y < r.high + 0.6 * r.size;
  });
  const { pairs, left } = pairsOf(found, near, isText);
  for (const d of pairs) {
    const centre = [(d.p[0] + d.q[0]) / 2, (d.p[1] + d.q[1]) / 2];
    d.circle = circles.find((c) => c.sweep > 1 && Math.abs(c.radius - d.long / 2) < 0.4 && distance(c.centre, centre) < 0.4);
  }
  const leaders = left.map((a) => ({ path: leaderOf(a, found.ends, near), circle: circleAt(a, circles) })).filter((l) => l.path && l.circle);
  const { list, head } = candidates(items, [...items.map((i) => i.r), ...[...others].filter(([, why]) => why === "note").map(([r]) => r)], { pairs, leaders, ends: found.ends, arrows: found.arrows, fans: fansOf(circles, found.arrows) });
  let done = assign(list, null);
  let lines = lengthsSay(done);
  if (lines) {
    done = assign(list, lines.perPoint);
    lines = lengthsSay(done) ?? lines;
  }
  const scale = { ...weigh(sheet.scale, unit, lines), said: sheet.scale && { of: sheet.scale.of, to: sheet.scale.to, text: sheet.scale.text }, fit: lines?.fit ?? 0, of: lines?.of ?? 0 };
  const perPoint = lines?.perPoint ?? null;

  const sizes = [];
  const alone = (item) => !done.get(item) && item.main.kind !== "note";
  // A page full of numbers without one dimension line is a table or a text.
  const words = items.filter(alone).length > 25 && !done.size;
  for (const item of items) {
    if (alone(item) && (item.main.loose || words)) {
      others.set(item.r, words ? "table" : "note");
      continue;
    }
    const box = (item.own ?? corners(item.r)).map(round);
    const at = round(middle(item.r));
    let got = done.get(item);
    const top = head(item);
    if (!got && top !== item && ["diameter", "radius"].includes(item.main.kind) && done.get(top)?.place.circle) {
      got = { place: { ...done.get(top).place, leader: null }, score: 0, next: null };
    }
    for (const [i, read] of item.reads.entries()) {
      const { kind, about, text, value, count, sure, hints } = read;
      const size = kind === "note" ? { kind, about, text, value, tolerance: null, count, others: [], hints, points: [at], fits: null, sure, reference: false } : finish(item, i === 0 ? got : null, { perPoint, views: sheet.views, circles, page });
      const on = size.points.every(([x, y]) => x >= 0 && y >= 0 && x <= page.width && y <= page.height);
      sizes.push({ ...size, points: on ? size.points : [], box, at });
    }
  }
  const boxes = frames(runs, others, near);
  const list2 = [...others].filter(([, why]) => why !== "frame").map(([r, why]) => ({ why, text: [r.text, ...(r.limits ?? []), r.after].filter(Boolean).join(" "), box: corners(r).map(round) }));
  for (const f of boxes) list2.push({ why: "frame", text: f.text, box: f.corners.map(round) });
  // What does not fit or has no line stands first; then as on the page, from top to bottom.
  const worry = (s) => (s.kind === "note" ? 2 : s.points.length && s.fits !== false && s.value !== null ? 1 : 0);
  sizes.sort((a, b) => worry(a) - worry(b) || a.at[1] - b.at[1] || a.at[0] - b.at[0]);
  return { state: "read", reader: READER, turn: -way, unit, scale, sizes, others: list2 };
}
