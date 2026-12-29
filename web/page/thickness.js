// The size that says how thick a flat part is, by the rule of the plugin (`is_thickness` and `is_flat` in plugin/src/build/flat.rs):
// it has no place on the drawing, and needs none (#31). Original code.

import names from "./thickness-names.js"; // format/thickness-names.json, which the plugin reads too

export const isThickness = (d) => d.kind === "length" && !d.points.length && names.includes(d.name?.trim().toLowerCase());
// Whether a work is the file of a flat part.
export const isFlatFile = ({ drawing, dimensions }) => drawing.lines?.length === 1 && dimensions.filter(isThickness).length === 1;
