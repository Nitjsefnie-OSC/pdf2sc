// A number across a round part without a sign for a diameter, which the reader took as one from what is drawn around it (#301): what
// the rules get of it for "Is this one round part?", and what a no to that changes in the work. When it is asked, only the rules say
// (plugin/page/src/make.rs). Original code.

// The place in the list -> the two ends of the length. A size that the person has made another kind is none.
export function withoutSign(dimensions, reading) {
  const all = dimensions.map((d, i) => [i, d.kind === "diameter" ? reading?.noSign.get(d.id) : null]);
  return Object.fromEntries(all.filter(([, ends]) => ends));
}

// The part is not round: they are lengths again, as they stand on the drawing. What the person has confirmed stays.
export function asLengths(dimensions, reading) {
  for (const [i, ends] of Object.entries(withoutSign(dimensions, reading))) {
    const d = dimensions[i];
    if (!d.confirmed) Object.assign(d, { kind: "length", text: d.text.replace(/^\u00d8/, ""), points: structuredClone(ends) });
  }
}
