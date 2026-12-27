// What limits a general tolerance to some sizes, or stands in a saved work or on another page (#56): it is never taken for
// all sizes, and what differs is said. Usage: node web/tests/limited.mjs <built page>. Original code.

import assert from "node:assert/strict";
import { at, check, done, general, page, usual } from "./blocks.mjs";
import { app, from } from "./sheet.mjs";

const { carryGeneral, generalLine } = await from("general.js");
const { typed } = await from("read-general.js");

// Words that limit a tolerance to some sizes, in a text of their own: it is never taken for all, and each size asks.
const T = (words, y, x = 480) => [words, x, y];
for (const [name, notes, number = "76.2"] of [
  ["ranges in three lines", [T("TOLERANCES ±0.5", 60), T("OVER 100 MM", 69), T("±0.1 UP TO 100 MM", 78)]],
  ["ranges below GENERAL", [T("GENERAL TOLERANCES ±0.5", 60), T("OVER 100 MM", 69), T("±0.1 UP TO 100 MM", 78)]],
  ["one line below", [T("TOLERANCES ±0.5", 60), T("UNDER 50 MM", 69)]],
  ["two lines below", [T("TOLERANCES ±0.5", 60), T("ALL DIMENSIONS", 69), T("ABOVE 100 MM", 78)]],
  ["the range above", [T("FOR SIZES BELOW 50 MM", 60), T("GENERAL TOLERANCES ±0.1", 69)]],
  ["the range beside", [T("GENERAL TOLERANCES ±0.5", 60), T("OVER 100 MM", 60, 610)]],
  ["signs", [T("TOLERANCES ±0.5", 60), T("> 100", 69)]],
  ["a range of numbers", [T("TOLERANCES ±0.1", 60), T("0-30", 69)]],
  ...["SIZES 100 TO 200 MM", "DIMENSIONS 100 - 200", "LENGTHS 100 TO 200", "100 THRU 200", "100 MM AND MORE", "100 AND UP"]
    .map((range) => [range, [T("GENERAL TOLERANCES ±0.5", 60), T(range, 69)]]),
  ["in German", [T("ALLGEMEINTOLERANZEN ±0.5", 60), T("ÜBER 100 MM", 69)]],
  ["below a standard", [T("GENERAL TOLERANCES ISO 2768-m", 60), T("UP TO 50 MM", 69)]],
  ["below the name and its value", [T("TOLERANCES", 60), T("LINEAR", 70), T("±0.4", 70, 520), T("UP TO 50 MM", 79)]],
  ["another value for holes", [T("TOLERANCES ±0.5", 60), T("HOLES ±0.1", 69)], "Ø20"],
  ["holes in the next line", [T("GENERAL TOLERANCES ±0.5", 60), T("DRILLED HOLES", 69)]],
  ["a kind of surface above", [T("MACHINED SURFACES", 60), T("GENERAL TOLERANCES ±0.1", 69)]],
  ["a material", [T("GENERAL TOLERANCES ±0.5", 60), T("ALUMINUM PARTS", 69)]],
  ["a range alone", [T("±0.1 UP TO 100 MM", 60)]],
]) {
  check(`limited, so asked: ${name}`, () => {
    const got = page(number, { notes });
    assert.equal(general(got).state, "doubt", JSON.stringify(general(got)));
    assert.equal(got.work.drawing.general_tolerance, undefined);
    assert.match(at(got, number), /^General tolerance: not clear /);
  });
}
check("the words that limit it are shown with it", () => {
  const { doubts } = general(page("76.2", { notes: [T("TOLERANCES ±0.5", 60), T("OVER 100 MM", 69)] }));
  assert.ok(doubts.some((d) => /TOLERANCES ±0\.5.*OVER 100 MM/.test(d.text)), JSON.stringify(doubts));
});
check("limited in the title block too", () => {
  const got = page("76.2", { rows: usual({ tolerances: ["GENERAL TOLERANCES ±0.5", "OVER 100 MM"] }) });
  assert.equal(general(got).state, "doubt", JSON.stringify(general(got)));
});
for (const [name, given] of [
  ["the next note by its number", { notes: [T("1. GENERAL TOLERANCES ±0.5", 60), T("2. BURRS UP TO 0.1 ON HOLES", 69)] }],
  ["the second line of the next note", { notes: [T("1. GENERAL TOLERANCES ±0.5", 60), T("2. BREAK SHARP EDGES", 68), T("OVER THE WHOLE LENGTH", 76)] }],
  ["the note before", { notes: [T("OVER THE WHOLE LENGTH", 60), T("2. BREAK SHARP EDGES", 68), T("3. GENERAL TOLERANCES ±0.5", 76)] }],
  ["a note without a limit", { notes: [T("GENERAL TOLERANCES ±0.5", 60), T("BREAK SHARP EDGES", 69)] }],
  ["a separate through dimension", { notes: [T("GENERAL TOLERANCES ±0.5", 60), T("100 THRU", 69, 180)] }],
  ["a detail reference on the next line", { notes: [T("GENERAL TOLERANCES ±0.5", 60), T("SEE DETAIL 100", 69)] }],
  ["the material below its label", { notes: [T("GENERAL TOLERANCES ±0.5", 60), T("MATERIAL", 69), T("STEEL", 78)] }],
  ["the material in one text", { notes: [T("GENERAL TOLERANCES ±0.5", 60), T("MATERIAL: STEEL", 69)] }],
  ["the usual block", { rows: usual({ tolerances: ["GENERAL TOLERANCES ±0.5"], material: "CAST IRON" }) }],
]) {
  check(`not limited: ${name}`, () => {
    const got = page("76.2", given);
    assert.equal(general(got).state, "read", JSON.stringify(general(got)));
    assert.match(at(got, "76.2"), /^General tolerance ±0\.5 mm/);
  });
}
for (const words of ["ALL DIMENSIONS ±0.1", "DIMENSIONS ±0.1 EXCEPT AS NOTED", "ISO 2768-2-K"]) {
  check(`asked when it stands alone: ${words}`, () => assert.equal(general(page("60", { notes: [[words, 480, 60]] })).state, "doubt"));
}
check("a saved value that is not the one of the drawing: both are said", () => {
  for (const [words, wrong] of [["GENERAL TOLERANCES ±0.3", { rules: [{ for: "all", places: null, upper: 5, lower: -5 }] }], ["GENERAL TOLERANCES ISO 2768-m", { standard: "ISO 2768-c" }]]) {
    const got = page("76.2", { notes: [[words, 480, 60]] });
    assert.doesNotMatch(generalLine(got.work.drawing, got.result), /saved work/);
    Object.assign(got.work.drawing.general_tolerance, wrong);
    assert.match(generalLine(got.work.drawing, got.result), /^General tolerance, from your saved work: (?:±5|ISO 2768-c)\. But the drawing says: GENERAL TOLERANCES (?:±0\.3|ISO 2768-m)\.$/);
    assert.match(at(got, "76.2"), /^General tolerance ±(?:5|0\.8) mm, .*from your saved work, not what the page reads on the drawing\.$/);
  }
});
check("another page: what stands there wins over one that was assumed", () => {
  for (const [words, state] of [["GENERAL TOLERANCES ±0.05", "read"], ["HOLE TOLERANCE ±0.05", "doubt"]]) {
    const one = page("60");
    one.work.drawing.general_tolerance = { from: "assumed", text: "ISO 2768-m", ...typed("ISO 2768-m", "mm") };
    const two = page("60", { notes: [[words, 480, 60]] });
    assert.equal(general(two).state, state);
    app.work = one.work;
    carryGeneral(one.work, one.result, two.work);
    app.work = two.work;
    assert.equal(two.work.drawing.general_tolerance?.from, state === "read" ? "drawing" : undefined);
    assert.match(at(two, "60"), state === "read" ? /^General tolerance ±0\.05 mm/ : /not clear/);
  }
});

done("a tolerance that is limited, saved or from another page");
