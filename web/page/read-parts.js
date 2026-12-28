// A list of parts without lines around it (#135): a row of heads such as ITEM, PART NO and NAME, and rows of cells below or
// above it. No number in it is a size. A list with lines around it is a table (read-sheet.js). Original code.

// What only a list of parts or a title block has as a head, and what stands beside it there.
const KEY = /^(?:ITEM|POS\.?|QTY\.?|QUANTITY|REQ'?D|MENGE|(?:ITEM|PART|FIND|STOCK|TEILE?|SACH)[ -]?(?:NO|NR|NUMBER|NUMMER)\.?|P\/N|PN)$/i;
const HEAD = /^(?:DESCRIPTION|(?:PART )?NAME|PART|TITLE|MATERIAL|MAT'?L|REMARKS|VENDOR|BENENNUNG|BEZEICHNUNG|WERKSTOFF)$/i;
const [KEYS, ROWS] = [20, 100]; // no page takes long because of them

const alike = (a, b) => a.along[0] * b.along[0] + a.along[1] * b.along[1] > 0.999 && Math.abs(a.size - b.size) < 0.15 * a.size;
const over = (a, b) => Math.min(a.x1, b.x1) > Math.max(a.x0, b.x0);

// The runs of all such lists. A row has a cell in the column of `key` and at least one more under the heads.
export function inParts(runs) {
  const out = new Set();
  for (const key of runs.filter((r) => KEY.test(r.text)).slice(0, KEYS)) {
    const near = runs.filter((r) => alike(key, r));
    const row = (r) => near.filter((o) => Math.abs(o.y - r.y) < 0.3 * key.size);
    const heads = row(key).filter((r) => KEY.test(r.text) || HEAD.test(r.text));
    if (heads.length < 2) continue;
    const column = near.filter((r) => over(r, key));
    for (const way of [-1, 1]) {
      let last = key;
      for (let i = 0; i < ROWS; i += 1) {
        const away = (r) => way * (r.y - last.y);
        const [next] = column.filter((r) => away(r) > 0.8 * key.size && away(r) < 3 * key.size).sort((a, b) => away(a) - away(b));
        const cells = next ? row(next).filter((r) => heads.some((h) => over(h, r))) : [];
        if (cells.length < 2) break;
        for (const r of [...heads, ...cells]) out.add(r);
        last = next;
      }
    }
  }
  return out;
}
