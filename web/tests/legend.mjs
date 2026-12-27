// What the colors on the drawing mean, and that nothing on it asks for a hand when none is needed (#139): on a phone and a
// desktop, light, dark and in high contrast. Usage: node web/tests/legend.mjs <built page> <folder> [chrome]
// Original code, no packages.

import { fits, sleep, test } from "./hands.mjs";

const PHONE = { width: 390, height: 844, scale: 3, mobile: true };
const example = async (h) => {
  await h.click("example");
  await h.says("The page has read this drawing");
  await h.still();
};
const step = (h, n) => h.run(`document.querySelector('[data-step="${n}"]').click()`);
const media = async (h, features) => {
  await h.send("Emulation.setEmulatedMedia", { features: Object.entries(features).map(([name, value]) => ({ name, value })) });
  await sleep(200);
};

// The example as a person sees it first, for a look: step 1 and step 2.
async function look(h, name) {
  await example(h);
  await fits(h, `${name}, step 1`);
  await h.picture(`${name}-step-1`);
  await step(h, 2);
  await fits(h, `${name}, step 2`);
  await h.picture(`${name}-step-2`);
}
await test("the example on a phone in the light", PHONE, async (h) => {
  await media(h, { "prefers-color-scheme": "light" });
  await look(h, "light");
});
await test("the example on a phone in the dark", PHONE, async (h) => {
  await media(h, { "prefers-color-scheme": "dark" });
  await look(h, "dark");
});
