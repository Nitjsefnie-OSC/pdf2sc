// Thins the lines of a scan to one pixel and follows them from crossing to crossing (#5). The thinning is the one of
// T. Y. Zhang and C. Y. Suen (Communications of the ACM 27(3), 1984) as textbooks describe it. Original code.

// `on(i)`: is this pixel ink of a line? Returns {w, h, b}: the middle lines, one pixel wide.
export function thinned({ w, h, b }, on) {
  const t = new Uint8Array(w * h);
  let list = [];
  for (let i = 0; i < b.length; i += 1) if (b[i] && on(i)) {
    t[i] = 1;
    list.push(i);
  }
  const around = [-w, -w + 1, 1, w + 1, w, w - 1, -1, -w - 1];
  // Which of the 256 neighbourhoods may go, in the first and in the second half of a round.
  const goes = [0, 1].map((half) => Uint8Array.from({ length: 256 }, (_, n) => {
    const p = around.map((__, k) => (n >> k) & 1);
    const all = p.reduce((a, v) => a + v, 0);
    const turns = p.filter((v, k) => !v && p[(k + 1) % 8]).length;
    const [up, right, down, left] = [p[0], p[2], p[4], p[6]];
    const sides = half === 0 ? up * right * down + right * down * left : up * right * left + up * down * left;
    return all >= 2 && all <= 6 && turns === 1 && sides === 0 ? 1 : 0;
  }));
  const code = (i) => {
    let n = 0;
    for (let k = 0; k < 8; k += 1) n |= t[i + around[k]] << k;
    return n;
  };
  for (let changed = true, rounds = 0; changed && rounds < 200; rounds += 1) {
    changed = false;
    for (const half of [0, 1]) {
      const gone = list.filter((i) => goes[half][code(i)]);
      for (const i of gone) t[i] = 0;
      if (gone.length) {
        changed = true;
        list = list.filter((i) => t[i]);
      }
    }
  }
  // Steps of a stair are two wide: a pixel goes when its neighbours hang together without it.
  for (const i of list) {
    const p = around.map((d) => t[i + d]);
    const corner = (a, c) => p[a] && p[c] && !p[(a + 5) % 8] && !p[(a + 4) % 8] && !p[(a + 6) % 8];
    if (corner(0, 2) || corner(2, 4) || corner(4, 6) || corner(6, 0)) t[i] = 0;
  }
  return { w, h, b: t, list: list.filter((i) => t[i]) };
}

// The runs of pixels between crossings and ends: [{points: [[x, y]], open: [bool, bool]}]; open: this end is free.
export function chainsOf({ w, b, list }) {
  const around = [-w, 1, w, -1, -w + 1, w + 1, w - 1, -w - 1];
  const next = (i) => around.map((d) => i + d).filter((k) => b[k]);
  const degree = new Map(list.map((i) => [i, next(i).length]));
  const node = (i) => degree.get(i) !== 2;
  const seen = new Set();
  const out = [];
  const xy = (i) => [i % w, Math.floor(i / w)];
  const follow = (from, first) => {
    const path = [from, first];
    seen.add(first);
    for (let [last, at] = [from, first]; !node(at);) {
      const on = next(at).filter((k) => k !== last && !path.slice(-3).includes(k));
      // An end at a crossing comes before a pixel that is only on the way.
      const go = on.find((k) => node(k)) ?? on.find((k) => !seen.has(k));
      if (go === undefined) break;
      path.push(go);
      if (node(go)) break;
      seen.add(go);
      [last, at] = [at, go];
    }
    return path;
  };
  const pairs = new Set();
  for (const i of list) {
    if (!node(i)) continue;
    for (const k of next(i)) {
      if (node(k)) {
        const key = i < k ? `${i} ${k}` : `${k} ${i}`;
        if (pairs.has(key)) continue;
        pairs.add(key);
        out.push([i, k]);
      } else if (!seen.has(k)) out.push(follow(i, k));
    }
  }
  // What is left are rings without a crossing.
  for (const i of list) if (!node(i) && !seen.has(i)) {
    seen.add(i);
    const path = follow(i, next(i)[0]);
    path.push(i);
    out.push(path);
  }
  return out.map((path) => ({ points: path.map(xy), open: [degree.get(path[0]) === 1, degree.get(path.at(-1)) === 1] }));
}
