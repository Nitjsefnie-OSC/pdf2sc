// Joins the numbers of a CAD page to its dimension lines, circles and angles (#5, #6): which line stands next to
// which number, by their places alone; only between two equal ones the scale decides. Original code.

import { covers } from "./read-arcs.js";
import { angle, distance } from "./geometry.js";
import { split } from "./read-limits.js";
import { boxOf } from "./read-near.js";
import { corners, middle } from "./read-texts.js";
import { mayCount } from "./read-twice.js";
import { together } from "./read-words.js";

const dot = (a, b) => a[0] * b[0] + a[1] * b[1];
const minus = (a, b) => [a[0] - b[0], a[1] - b[1]];

// How well a run stands at a dimension line, 0 is best; Infinity when it does not.
function atPair(r, d, ends) {
  const em = r.size;
  const on = corners(r).map((c) => minus(c, d.p)).map((c) => [dot(c, d.way), d.way[0] * c[1] - d.way[1] * c[0]]);
  const [t0, t1] = [Math.min(...on.map((c) => c[0])), Math.max(...on.map((c) => c[0]))];
  const [h0, h1] = [Math.min(...on.map((c) => c[1])), Math.max(...on.map((c) => c[1]))];
  const away = h0 <= 0 && h1 >= 0 ? 0 : Math.min(Math.abs(h0), Math.abs(h1));
  const centre = (h0 + h1) / 2;
  const gap = d.gap && dot(minus(d.gap, d.p), d.way);
  if (d.gap && t0 - 0.5 * em < gap && t1 + 0.5 * em > gap && away === 0) return Math.min(1, Math.abs(centre) / em);
  if (t0 > -0.6 * em && t1 < d.long + 0.6 * em && away < 1.1 * em) return (d.inside ? 0.2 : 0.1) + away / em + (d.gap ? 2 : 0);
  if (d.inside && t0 < d.long && t1 > 0 && away < 0.9 * em && !d.gap) return 0.6 + away / em;
  if (d.inside && !d.gap && d.from > -1 && d.to < d.long + 1) return Math.min(Math.abs(t0 - d.long), Math.abs(t1)) < 1.3 * em && Math.abs(centre) < 0.9 * em ? 0.8 : Infinity;
  // Where the next arrow of a chain stops the line, no number stands at its end.
  const [before, after] = d.shut;
  const beside = Math.min(after ? Infinity : Math.abs(t0 - d.to), before ? Infinity : Math.abs(d.from - t1));
  if (beside < 1.3 * em && Math.abs(centre) < 0.9 * em) return 0.15 + beside / em / 2;
  if (away < 1.1 * em && ((t0 > d.long - 0.5 * em && t1 < d.to + 0.8 * em) || (t1 < 0.5 * em && t0 > d.from - 0.8 * em))) return 0.4 + away / em;
  // The line goes on to the number with a bend. The line itself, which runs back to its other end, is none;
  // one that goes on almost straight is.
  const box = boxOf(corners(r, 0.9 * em));
  const bends = (p, out) => Math.abs(d.way[0] * p[1] - d.way[1] * p[0]) > 0.6 || dot(d.way, p) * out > 0;
  for (const [s, out] of [...(before ? [] : [[d.from, -1]]), ...(after ? [] : [[d.to, 1]])]) {
    const end = [d.p[0] + d.way[0] * s, d.p[1] + d.way[1] * s];
    for (const l of ends.in([end[0] - 0.6, end[1] - 0.6, end[0] + 0.6, end[1] + 0.6])) {
      const far = distance(l[0], end) < distance(l[1], end) ? l[1] : l[0];
      if (distance(far, end) > 2 && bends(minus(far, end), out) && far[0] > box[0] && far[0] < box[2] && far[1] > box[1] && far[1] < box[3]) return 0.7;
    }
  }
  // A slanted line that goes on over its arrow and ends at the number, or under it.
  for (const [s, over] of [[d.from, before ? 0 : -d.from], [d.to, after ? 0 : d.to - d.long]]) {
    const [x, y] = r.local([d.p[0] + d.way[0] * s, d.p[1] + d.way[1] * s]);
    const near = Math.hypot(Math.max(r.x0 - x, 0, x - r.x1), Math.max(r.low - y, 0, y - r.high)) / em;
    if (over > 2 && near < 0.6) return 0.5 + near;
  }
  return Infinity;
}

// The same for a line with an arrow that leads to the number: how far its end, or its last piece, is away.
function atLeader(r, path) {
  const [end, before] = [r.local(path.at(-1)), r.local(path.at(-2))];
  const em = r.size;
  const dx = Math.max(r.x0 - end[0], 0, end[0] - r.x1);
  const dy = Math.max(r.low - end[1], 0, end[1] - r.high);
  const near = Math.hypot(dx, dy) / em;
  if (near < 1.1) return 0.3 + near;
  const flat = Math.abs(end[1] - before[1]) < 0.3 && Math.min(end[0], before[0]) < r.x0 + 0.5 * em && Math.max(end[0], before[0]) > r.x1 - 0.5 * em;
  const under = r.low - end[1];
  return flat && under > -0.3 * em && under < 0.8 * em ? 0.4 + Math.abs(under) / em : Infinity;
}

// Lines of text right below each other are one callout: 3X Ø.089 over 4-40 UNC. Gives each run the run above it.
export function above(runs) {
  const up = new Map();
  const order = [...runs].sort((a, b) => b.y - a.y);
  for (const [i, low] of order.entries()) {
    // The nearest one above, with nearly the same letters, that covers at least half of the shorter line.
    for (let k = i - 1; k >= 0 && order[k].y - low.y < 4 * low.size; k -= 1) {
      const r = order[k];
      const space = r.low - low.high;
      const over = Math.min(r.x1, low.x1) - Math.max(r.x0, low.x0);
      const like = dot(r.along, low.along) > 0.999 && Math.abs(r.size - low.size) < 0.15 * low.size;
      if (!like || space > 0.7 * low.size || space < -0.5 * low.size || r.y - low.y < 0.5 * low.size || over < 0.5 * Math.min(r.x1 - r.x0, low.x1 - low.x0)) continue;
      up.set(low, r);
      break;
    }
  }
  return up;
}

// Two arrows on a round line that is not drawn whole: its middle is where the lines across the arrows meet.
function bent(a, b) {
  const [u, v] = [[-a.way[1], a.way[0]], [-b.way[1], b.way[0]]];
  const cross = u[0] * v[1] - u[1] * v[0];
  if (Math.abs(cross) < 0.02) return null;
  const [dx, dy] = minus(b.tip, a.tip);
  const s = (dx * v[1] - dy * v[0]) / cross;
  const centre = [a.tip[0] + u[0] * s, a.tip[1] + u[1] * s];
  const [ra, rb] = [distance(centre, a.tip), distance(centre, b.tip)];
  // An arrow is a straight piece on the round line, so its way is off by up to half of its own turn.
  return ra > 4 && Math.abs(ra - rb) < 0.04 * ra + 0.5 ? { centre, radius: (ra + rb) / 2, tips: [a.tip, b.tip] } : null;
}

const off = (fan, value) => {
  const m = angle(fan.centre, ...fan.tips);
  return Math.min(Math.abs(m - value), Math.abs(360 - m - value));
};

function angles({ r, main }, { fans, arrows }, add) {
  const c = middle(r);
  const em = r.size;
  for (const fan of fans) {
    const away = Math.abs(distance(c, fan.centre) - fan.radius);
    const nearest = Math.min(...fan.tips.map((t) => distance(t, c)));
    if (away < 3 * em && (nearest < Math.max(6 * em, 1.2 * fan.radius) || covers(fan, c))) add({ fan }, away / em / 2);
  }
  // Without a whole round line only two arrows that make this very angle count.
  const close = arrows.filter((a) => distance(a.tip, c) < 14 * em).slice(0, 40);
  for (const [i, a] of close.entries()) for (const b of close.slice(i + 1)) {
    const fan = main.value && bent(a, b);
    if (!fan) continue;
    const away = Math.abs(distance(c, fan.centre) - fan.radius);
    if (away < 3 * em && off(fan, main.value) < Math.max(1.5, 0.03 * main.value)) add({ fan }, 1 + away / em / 2);
  }
}

// Holes named one below the other, each by a leader of its own, are no callout: the leader of a row ends at an end of this row and
// of no other one (#48). `up` loses these pairs.
function apart(up, items, leaders) {
  const signed = new Map(items.filter(({ main }) => main.signed && ["diameter", "radius"].includes(main.kind)).map(({ r }) => [r, null]));
  const own = (r) => {
    if (!signed.get(r)) signed.set(r, new Set(leaders.filter(({ path }) => {
      const [x, y] = r.local(path.at(-1));
      return y > r.low - 0.1 * r.size && y < r.high + 0.1 * r.size && Math.min(Math.abs(x - r.x0), Math.abs(x - r.x1)) < 1.1 * r.size;
    }).map(({ arrow }) => arrow)));
    return signed.get(r);
  };
  for (const [low, r] of up) {
    if (!signed.has(low) || !signed.has(r)) continue;
    const [a, b] = [own(low), own(r)];
    if (a.size && b.size && ![...a].some((arrow) => b.has(arrow))) up.delete(low);
  }
}

// All places where a size could be measured: {item, place, score}, the best first. `head` gives the first
// item of the callout that an item stands in.
export function candidates(items, runs, { pairs, leaders, fans, arrows, ends }) {
  const out = [];
  const up = above(runs);
  apart(up, items, leaders);
  const top = (r) => {
    let t = r;
    for (let i = 0; i < 8 && up.has(t); i += 1) t = up.get(t);
    return t;
  };
  const rows = new Map();
  for (const r of runs) {
    const t = top(r);
    if (!rows.has(t)) rows.set(t, []);
    rows.get(t).push(r);
  }
  const sized = new Map();
  for (const item of items) {
    if (item.main.kind === "note") continue;
    const t = top(item.r);
    if (!sized.has(t)) sized.set(t, []);
    sized.get(t).push(item);
  }
  const head = (item) => (sized.get(top(item.r)) ?? [item]).reduce((a, b) => (b.r.y > a.r.y ? b : a));
  for (const item of items) {
    const { r, main } = item;
    if (main.kind === "note") continue;
    const add = (place, score) => { if (score < Infinity) out.push({ item, place, score: score + (main.loose && main.value === null ? 0.8 : 0) }); };
    if (main.kind === "angle") angles(item, { fans, arrows }, add);
    if (main.kind === "angle") continue;
    const block = rows.get(top(r));
    // The only size of a callout can stand at its line with all its words: .250 TYP over HOLE SPACING.
    const whole = block.length > 1 && sized.get(top(r)).length === 1 && {
      ...r, x0: Math.min(...block.map((b) => b.x0)), x1: Math.max(...block.map((b) => b.x1)), low: Math.min(...block.map((b) => b.low)), high: Math.max(...block.map((b) => b.high)),
    };
    // When its limits hang to one side of it (`row`), the number by itself says more than all of it.
    const parts = r.row ? [[{ ...r, ...r.row }, 0], [r, 0.2]] : [[r, 0]];
    if (whole) parts.push([whole, 0.2]);
    if (main.kind !== "radius") for (const pair of pairs) add({ pair, circle: pair.circle }, Math.min(...parts.map(([part, more]) => more + atPair(part, pair, ends))));
    if (head(item) === item) for (const leader of leaders) {
      add({ circle: leader.circle, tip: leader.path[0], leader }, Math.min(...block.map((b) => atLeader(b, leader.path))) + (main.signed ? 0 : 1));
    }
  }
  return { list: out.sort((a, b) => a.score - b.score), head };
}

export const lengthOf = (kind, place) => (place.circle ? place.circle.radius * (kind === "radius" ? 1 : 2) : place.pair.long);

// Gives each size its place. When two places are as good, the one that fits the scale wins, once it is known.
// `before`: the sizes that have their places already.
export function assign(list, perPoint, before = new Map()) {
  const key = (place) => place.fan ?? place.leader?.arrow ?? place.pair;
  const done = new Map();
  const taken = new Map([...before].map(([item, { place }]) => [key(place), item]));
  const misfit = ({ item, place }) => Boolean(perPoint && !place.fan && item.main.value)
    && Math.abs(lengthOf(item.main.kind, place) * perPoint - item.main.value) > Math.max(0.02 * item.main.value, 1.5 * perPoint);
  // What only looks like a place (read-none.js) holds a number that fits it, and is no reason to doubt another one.
  const real = ({ item, place }) => !place.pair?.none || Boolean(perPoint && item.main.value && !misfit({ item, place }));
  const sorted = list.filter(real).map((x) => ({ ...x, bare: x.score, off: misfit(x) })).map((x) => ({ ...x, score: x.score + (x.off ? 1.5 : 0) })).sort((a, b) => a.score - b.score);
  const [lost, ways] = [[], new Map()];
  for (const c of sorted) {
    if (!ways.has(c.item)) ways.set(c.item, new Map());
    const own = ways.get(c.item);
    if (!own.has(key(c.place))) own.set(key(c.place), c.score);
    const mine = done.get(c.item);
    if (taken.has(key(c.place))) {
      if (!mine) lost.push(c);
      continue;
    }
    if (mine) {
      // The same two ends found in two ways are no second place.
      if (!c.place.fan || !mine.place.fan || distance(c.place.fan.centre, mine.place.fan.centre) > 3) mine.next ??= c.score;
      continue;
    }
    done.set(c.item, { ...c, next: null });
    taken.set(key(c.place), c.item);
  }
  // A place that went to another number is a second one all the same when the two could change places: as much worse as
  // that makes both of them together. A number that has no other place to go to is no reason for a doubt.
  for (const c of lost) {
    const [mine, other] = [done.get(c.item), done.get(taken.get(key(c.place)))];
    const back = mine && other && ways.get(other.item).get(key(mine.place));
    if (back === undefined) continue;
    const worse = c.score + back - mine.score - other.score;
    for (const x of [mine, other]) x.next = Math.min(x.next ?? Infinity, x.score + worse);
  }
  // The length must not hide that a number stands at another line, which it does not fit: that line may be the wrong one.
  // Only when that line has a number of its own, which fits and stands nowhere better, is the choice clear.
  const best = new Map();
  for (const c of sorted) best.set(c.item, Math.min(best.get(c.item) ?? Infinity, c.bare));
  const own = (got) => got && !got.off && got.bare < best.get(got.item) + 0.01;
  for (const c of sorted) {
    const mine = done.get(c.item);
    // A narrow place without a number, right beside the line that this one was given to.
    const { inside, not = [], beside = [] } = c.place.pair ?? {};
    const next = !inside && [...not, ...beside].includes(mine?.place.pair);
    if (mine && c.off && !mine.off && (c.bare < mine.bare + 0.25 || next) && !own(done.get(taken.get(key(c.place))))) mine.moved = true;
  }
  shifted(done, taken, ways);
  // The number that it pushed out to another line is as doubtful.
  for (const c of lost) if (done.has(c.item) && done.get(taken.get(key(c.place)))?.moved) done.get(c.item).moved = true;
  return done;
}

// Do the tolerances of both units say the same? Each number is rounded by itself: at most by the last digit that its text
// has, and never by a third.
function sameTolerance(mm, inch) {
  const digits = ({ r }) => Math.max(...[r.text, ...(r.limits ?? r.pair ?? [])].map((t) => Math.max(0, ...[...t.matchAll(/[.,](\d+)/g)].map((m) => m[1].length))));
  const slip = 0.6 * (25.4 * 10 ** -digits(inch) + 10 ** -digits(mm));
  return ["upper", "lower"].every((k) => {
    const [a, b] = [mm.main.tolerance[k], inch.main.tolerance[k] * 25.4];
    return Math.abs(a - b) <= Math.min(slip, 0.34 * Math.max(Math.abs(a), Math.abs(b)) + 1e-9);
  });
}

// A number that is left without any place, because another one took it: that one may stand at the wrong line, when it has a
// second one that nobody took. In close rows each number can have taken the line of the one before: all of them are asked.
function shifted(done, taken, ways) {
  const near = (item) => [...(ways.get(item) ?? [])].filter(([, score]) => score < 1).map(([k]) => k);
  // Those that could go to a free line, at once or when others move on too.
  const could = new Set();
  for (let more = true; more;) {
    more = false;
    for (const item of done.keys()) if (!could.has(item) && near(item).some((k) => !taken.has(k) || (taken.get(k) !== item && could.has(taken.get(k))))) more = Boolean(could.add(item));
  }
  const open = [...ways.keys()].filter((item) => !done.has(item));
  for (const item of open) for (const k of near(item)) {
    const taker = taken.get(k);
    if (!could.has(taker) || done.get(taker).pushed) continue;
    done.get(taker).pushed = true;
    open.push(taker);
  }
}

// The second unit of a size, right above or below it: 25.40 over 1.000. Returns Map(run that is only the
// second unit -> the item that it belongs to), and lets that item cover both. When the unit is not known, the number
// without brackets is the size, and the two together say its unit.
export function secondUnit(items, unit, near) {
  const second = new Map();
  const plain = items.filter((i) => i.reads.length === 1 && i.main.value && ["length", "diameter", "radius"].includes(i.main.kind));
  for (const mm of plain) for (const inch of plain) {
    const [a, b] = [mm.r, inch.r];
    if (mm === inch || second.has(a) || second.has(b) || Math.abs(a.y - b.y) > 2 * a.size || dot(a.along, b.along) < 0.999 || Math.min(a.x1, b.x1) < Math.max(a.x0, b.x0)) continue;
    const [digits, coarse] = [inch, mm].map((i) => i.main.text.split(/[.,]/)[1]?.length ?? 0);
    // Square brackets say that it is a second unit: then only the last digit is rounded, .8 [.03]. Without them it must fit better.
    const bracket = /[[\]]/.test(a.text + b.text);
    const miss = Math.abs(mm.main.value / 25.4 - inch.main.value);
    if (miss > 0.6 * 10 ** -digits) continue;
    // A small size over its rounded inches, 0.8 over .03, is asked about; not when a dimension line goes between them.
    const rough = !bracket && miss > 0.03 * inch.main.value;
    if (rough && !(unit === "mm" && inch.main.value < 1 && digits > coarse && digits > 1 && mm.main.kind === inch.main.kind && !split(near, ...(a.y > b.y ? [a, b] : [b, a])))) continue;
    if (mm.main.kind !== inch.main.kind && mm.main.signed && inch.main.signed) continue;
    if (!unit && !bracket) continue;
    const own = unit ?? (/^\[/.test(b.text) ? "mm" : "inch");
    const [main, other] = own === "mm" ? [mm, inch] : [inch, mm];
    if (!unit) main.main.unit ??= own;
    second.set(other.r, main);
    const box = { x0: Math.min(a.x0, b.x0), x1: Math.max(a.x1, b.x1), low: Math.min(a.low, b.low), high: Math.max(a.high, b.high), row: undefined };
    const said = main === mm ? "inches" : "millimeters";
    if (mayCount(other.r.text)) {
      main.main.hints.push(`Beside it stands ${other.r.text}. It can be a count, or the same size in ${said}.`);
      Object.assign(main.main, { sure: main.main.sure * 0.75, look: true, words: together(main.main.words, other.r.text) });
    } else main.main.hints.push(`Beside it stands the same size in ${said}: ${[other.r.text, ...(other.r.limits ?? other.r.pair ?? [])].join(" ")}.`);
    if (rough) {
      main.main.sure *= 0.8;
      main.main.look = true;
      main.main.hints.push("The two are the same only when the inches are rounded. Look whether these are two sizes.");
    }
    // What only the other one says is not lost with it.
    const [a1, b1] = [main.main, other.main];
    const differ = Boolean(a1.tolerance && b1.tolerance) && !sameTolerance(mm, inch);
    if (differ) {
      a1.sure *= 0.8;
      a1.hints.push("The tolerances of the two units are not the same. Look which one is right.");
    }
    if (differ || (b1.tolerance && !a1.tolerance) || b1.count !== a1.count || (b1.words && b1.words !== a1.words)) {
      a1.look = true;
      a1.words = together(a1.words, other.r.text);
    }
    a1.counted ||= b1.counted;
    main.own = corners(main.r);
    main.r = Object.assign(Object.create(null), main.r, box);
  }
  return second;
}
