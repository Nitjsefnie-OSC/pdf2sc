// What the page says about a size (read.js, read-beside.js, read-words.js), as the codes of the doubts in reader/src/sizes/doubt.rs.
// sizes.mjs takes it, so that no doubt of the page is lost in the library. Original code, no packages.

const NEAR = ["Near", "Crowd"];
const WORDS = ["NotYet(Words)", ...NEAR];
// Each: what the page says, and the doubts of the library that say it too. No doubts: it is only told, and asks nothing.
const SAYS = [
  [/^Another dimension line is as near/, ["AsNear"]],
  [/^The number fits this line, but it also stands/, ["OnlyFits"]],
  [/^Another number stands at this line too/, ["Pushed"]],
  [/^The line leads to a circle, but no Ø or R/, ["NoSign"]],
  [/^The arrow stands at another circle/, ["OtherCircle"]],
  [/^Not joined to a line/, ["NotJoined"]],
  [/^The number does not fit the length/, ["DoesNotFit"]],
  [/^Something is drawn before this number/, ["OddSign"]],
  [/^A line of the drawing runs through the bar/, ["CrossedBar"]],
  [/^Close to it stands? /, ["MaybeLimits"]],
  [/^Two limits stand here/, ["MaybeLimits", "NoValue"]],
  [/^(?:On one side of this number a bracket|Two brackets are drawn)/, ["Bracket"]],
  [/^It stands in square brackets/, ["SquareBrackets"]],
  [/which is not the same size in another unit\.$/, ["NotTheSame"]],
  [/^The two are the same only when the inches are rounded/, ["Rough"]],
  [/^Beside it stands .* It can be a count/, ["NotYet(Count)"]],
  [/^The tolerances of the two units are not the same/, ["NotYet(Tolerance)"]],
  [/^So the first number is in/, ["OtherUnit"]],
  [/^This says (?:mm|inch), but the drawing is set to/, ["OtherUnit"]],
  [/^It stands .*, where a number is seldom a size/, ["Where"]],
  [/^It stands among many lines/, ["Where"]],
  [/finds \d+ circles? of this size/, ["Circles"]],
  [/^(?:A tolerance frame stands at it)/, ["Frame"]],
  [/^A comment, a stamp or a form field/, ["Comment"]],
  [/^The file hides a text here/, ["Hidden"]],
  [/^A letter of this text cannot be read/, ["Strange"]],
  [/^So many texts stand around it/, ["Crowd"]],
  [/stands a little away from the number, and is taken as its/, NEAR],
  [/^Near it stands /, NEAR],
  [/ stands near it(?:\.|,| too)/, NEAR],
  [/ stands beside it, and as near to another size/, NEAR],
  [/^Beside it stands .* does not know what that means/, NEAR],
  [/^And \d+ more texts stand near it/, NEAR],
  [/^(?:Other words stand beside it|In its text also stands|Not read: )/, WORDS],
  [/^(?:Typical \(TYP\)|Only a limit|A fit stands beside it|Basic size: the exact one|Equally spaced|Of a bolt circle|A square|Of a ball|The signs of a diameter and of a radius)/, WORDS],
  [/^It is read as a diameter, because of the word|^A whole number at this word/, WORDS],
  [/^A chamfer \(/, ["NotYet(Chamfer)"]],
  [/^(?:It is read as \d+ times|How many times is not)/, ["NotYet(Count)", ...NEAR]],
  [/^(?:The tolerance .* is not read|More than one tolerance|Only one limit|One limit)/, ["NotYet(Tolerance)", ...NEAR]],
  [/^The page does not know whether .* belongs to the hole or to its depth/, ["NotYet(Depth)", "NotYet(Tolerance)"]],
  [/can mean two numbers|not written as|is no number|cannot have 0 below|more than 0|too large|is one or more|without the 0|can be a fraction/i, ["NoValue"]],
  [/^In brackets(?: or marked REF)?: only for reference/, null],
  [/^Beside it stands the same size in /, null],
  [/^Basic size \(in a box\)/, null],
  [/^Of a counter/, null],
  [/^It fits the scale /, null],
];

// The doubts of the page that the library does not have for the same size; also what is not known here, so that a new sentence of the page is
// looked at.
export function lost(hints, codes) {
  const out = [];
  for (const hint of hints) {
    const says = SAYS.find(([test]) => test.test(hint));
    if (!says) out.push(`says nothing like: ${hint}`);
    else if (says[1] && !says[1].some((code) => codes.includes(code))) out.push(`does not say ${says[1][0]}`);
  }
  return [...new Set(out)];
}
