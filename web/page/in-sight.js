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

// `texts`: those of pdf.js. `drawn`: [{text, hidden}], all that the page draws, in its order. Returns for each text
// null when it is hidden, else {text, from, to, unsure}: what is to be seen of it, which part of its length that is
// (0 to 1), and whether the page cannot tell for sure.
export function inSight(texts, drawn) {
  if (!drawn.some(({ hidden }) => hidden)) return texts.map((text) => ({ text, from: 0, to: 1, unsure: false }));
  const all = [];
  const hidden = [0]; // how many hidden letters stand before each one
  for (const d of drawn) for (const c of letters(d.text)) {
    all.push(c);
    hidden.push(hidden.at(-1) + (d.hidden ? 1 : 0));
  }
  const some = texts.flatMap(letters);
  const early = first(some, all);
  const late = early && first(some.toReversed(), all.toReversed()).map((i) => all.length - 1 - i).reverse();
  let k = -1;
  // Letters outside of the page are not in `texts`: then there can be more than one place. When the order is another
  // one, as in a script from right to left, it can be any.
  const look = () => {
    k += 1;
    const [a, z] = early ? [early[k], late[k] + 1] : [0, all.length];
    const n = hidden[z] - hidden[a];
    return n === 0 ? "seen" : n === z - a ? "hidden" : "unsure";
  };
  return texts.map((text) => {
    const signs = [...text];
    const looks = signs.map((c) => (BLANK.test(c) ? "" : look()));
    if (!looks.includes("hidden")) return { text, from: 0, to: 1, unsure: looks.includes("unsure") };
    const kept = looks.map((l) => l === "seen" || l === "unsure");
    if (!kept.includes(true)) return null;
    // Only a part of it is hidden. Where the other part begins and ends is then measured by the number of letters.
    const rest = signs.map((c, i) => (looks[i] === "hidden" ? " " : c)).join("").replace(/\s+/g, " ").trim();
    return { text: rest, from: kept.indexOf(true) / signs.length, to: (kept.lastIndexOf(true) + 1) / signs.length, unsure: true };
  });
}
