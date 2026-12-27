// Which texts of a PDF page does a person see (#6)? pdf.js gives the texts without saying which of them stand on a
// layer that is off or are invisible, and it can put a hidden and a visible one together. But it takes them from the
// page in the order in which they are drawn, so each letter is found again there, whatever lies at the same place.
// A matching of our own: the first and the last place in that order where a letter can belong. Original code.

const BLANK = /^[\s\p{Cf}]$/u; // pdf.js leaves out and adds spaces, and leaves out marks without a shape
const letters = (text) => [...text].filter((c) => !BLANK.test(c));

// For each letter the first place in `all` where it can be, when the ones before it have theirs; null: there is none.
function first(some, all) {
  const out = [];
  let i = 0;
  for (const c of some) {
    while (i < all.length && all[i] !== c) i += 1;
    if (i === all.length) return null;
    out.push(i);
    i += 1;
  }
  return out;
}

// pdf.js turns the letters of a script from right to left around: such a text is not looked for letter by letter, but
// stands between the ones before and behind it.
const TURNED = /[\p{Script=Hebrew}\p{Script=Arabic}\p{Script=Syriac}\p{Script=Thaana}]/u;
const MOST = 60; // pieces of the page in which one text is looked for

// `texts`: those of pdf.js. `drawn`: [{text, hidden, clip}], all that the page draws, in its order; `clip`: the box outside
// of which nothing of it is seen, or null. Returns for each text null when it is hidden, else {text, from, to, unsure,
// clips}: what is to be seen of it, which part of its length that is (0 to 1), whether the page cannot tell for sure, and
// the boxes that can be its own, or null when it has none or that is not known.
export function inSight(texts, drawn) {
  const one = drawn.every(({ clip = null }) => String(clip) === String(drawn[0].clip ?? null));
  if (one && !drawn.some(({ hidden }) => hidden)) return texts.map((text) => ({ text, from: 0, to: 1, unsure: false, clips: drawn[0]?.clip ? [drawn[0].clip] : null }));
  const all = [];
  const hidden = [0]; // how many hidden letters stand before each one
  const piece = []; // which piece of the page each letter is in
  for (const [i, d] of drawn.entries()) for (const c of letters(d.text)) {
    all.push(c);
    piece.push(i);
    hidden.push(hidden.at(-1) + (d.hidden ? 1 : 0));
  }
  let some = texts.flatMap(letters);
  let early = first(some, all);
  const loose = !early && texts.some((t) => TURNED.test(t));
  if (loose) {
    some = texts.filter((t) => !TURNED.test(t)).flatMap(letters);
    early = first(some, all);
  }
  const late = early && first(some.toReversed(), all.toReversed()).map((i) => all.length - 1 - i).reverse();
  let k = -1;
  // Letters outside of the page are not in `texts`: then there can be more than one place. When the order is another
  // one, as in a script from right to left, it can be any.
  const at = (turned) => {
    if (!early) return [0, all.length];
    if (turned) return [k < 0 ? 0 : early[k] + 1, k + 1 < some.length ? late[k + 1] : all.length];
    k += 1;
    return [early[k], late[k] + 1];
  };
  const look = ([a, z]) => {
    const n = hidden[z] - hidden[a];
    return n === 0 ? "seen" : n === z - a ? "hidden" : "unsure";
  };
  const clipsOf = (places) => {
    const [a, z] = [piece[Math.min(...places.map((p) => p[0]))], piece[Math.max(...places.map((p) => p[1])) - 1]];
    if (!early || !(z - a < MOST)) return null;
    const clips = drawn.slice(a, z + 1).filter((d) => !d.hidden).map((d) => d.clip ?? null);
    return clips.includes(null) || !clips.length ? null : clips;
  };
  return texts.map((text) => {
    const signs = [...text];
    const turned = loose && TURNED.test(text);
    const places = signs.map((c) => (BLANK.test(c) ? null : at(turned)));
    const looks = places.map((p) => (p ? look(p) : ""));
    const clips = clipsOf(places.filter(Boolean));
    if (!looks.includes("hidden")) return { text, from: 0, to: 1, unsure: looks.includes("unsure"), clips };
    const kept = looks.map((l) => l === "seen" || l === "unsure");
    if (!kept.includes(true)) return null;
    // Only a part of it is hidden. Where the other part begins and ends is then measured by the number of letters.
    const rest = signs.map((c, i) => (looks[i] === "hidden" ? " " : c)).join("").replace(/\s+/g, " ").trim();
    return { text: rest, from: kept.indexOf(true) / signs.length, to: (kept.lastIndexOf(true) + 1) / signs.length, unsure: true, clips };
  });
}
