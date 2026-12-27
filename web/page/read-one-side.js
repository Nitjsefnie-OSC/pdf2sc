// A tolerance to one side with only its own limit written, as on old US drawings (#141): 1.21-.02 is 1.21 with +0 and -.02.
// What it means: the issue; the forms were counted on ten sheets of DOD-STD-00100D. When it is taken without a look:
// docs/decisions/141-one-sided-tolerances.md. Original code.

// One limit with its sign and a point, for the pattern of a size (read-words.js): 60-32 and 60 -40 are none.
export const ONE = String.raw`[+-] ?(?:\d+[.,]\d+|[.,]\d+)(?![\d.,/\u2044])`;
const ALONE = new RegExp(`^${ONE}$`);

const amount = (s) => Number(s.replace(/^[+-] ?/, "").replace(",", "."));
const digits = (s) => s.split(/[.,]/)[1]?.length ?? 0;

// {text: both limits, as a person types them, sure, hint}; null when `limit` cannot be one. `number`: as it is written, of
// the size `value`. 1.01-1.03 and 1.03-1.01 are two limits of one size or a range, and stay a question.
export function oneSide(number, value, limit, inch) {
  if (!value || !ALONE.test(limit)) return null;
  const [n, less] = [amount(limit), limit[0] === "-"];
  if (!(n > 0) || (less && n >= 0.75 * value)) return null;
  const said = limit.replace(/^([+-]) /, "$1");
  const range = less && n > 0.5 * value;
  // The sheets that write it so are in inches and give the limit as many digits as the size. All else is asked.
  const sure = inch && !range && n <= value && digits(limit) === digits(number) && limit === said;
  const other = range ? ` It can also be a size between ${said.slice(1)} and ${number}.` : "";
  return { text: less ? `0 ${said}` : `${said} 0`, sure, hint: `Only one limit is written: ${number}${limit}. The page takes 0 for the other one.${other}` };
}
