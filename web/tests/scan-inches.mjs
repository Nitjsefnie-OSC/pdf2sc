// A person with a scan whose sizes are fractions (#83), on a telephone, light and dark: inches are filled in with the
// reason, one press changes it, 1 3/8 stands before 13/8, and one line says what to do.
// Usage: node web/tests/scan-inches.mjs <built page> <folder> [chrome]. Original code, no packages.

import assert from "node:assert/strict";
import { fits, test } from "./hands.mjs";

const SHEET = new URL("../../tests/public/navy-step.png", import.meta.url).pathname;
const step = (h, n) => h.run(`document.querySelector('[data-step="${n}"]').click()`);
const unit = (h) => h.run(`document.querySelector('[name="unit"]:checked').value`);

await test("a sheet in fractions on a telephone", { width: 390, height: 844, scale: 2, mobile: true }, async (h) => {
  await h.choose(SHEET);
  await h.until(`${h.id("way")}?.open`, 130_000);
  for (let i = 0; i < 4; i += 1) {
    const now = await h.run(`Number(${h.id("way-picture")}.dataset.turn)`);
    if (now === 0) break;
    await h.click("way-right");
    await h.until(`Number(${h.id("way-picture")}.dataset.turn) !== ${now}`);
  }
  await h.click("way-yes");
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`, 130_000);
  assert.deepEqual([await unit(h), await h.text("unit-why")], ["inch", "The sizes are fractions, so it is in inches. Please check."]);
  await fits(h, "step 1");
  const both = async (name) => {
    for (const value of ["light", "dark"]) {
      await h.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value }] });
      await h.picture(`${name}-${value}`);
    }
  };
  await h.run(`${h.id("unit-why")}.scrollIntoView({ block: "center" })`);
  await both("1-unit");
  await step(h, 2);
  assert.match(await h.text("left"), /^5 sizes read\. Compare each one with its picture\./);
  assert.ok((await h.rows()).some((r) => /1 3\/8 \(1\.375 inch\)/.test(r)), (await h.rows()).join("\n"));
  await fits(h, "step 2");
  await h.run(`${h.id("left")}.scrollIntoView({ block: "start" })`);
  await both("2-list");
  await h.run(`[...document.querySelectorAll("#list .row")].find((r) => /1 3\\/8/.test(r.innerText)).click()`);
  assert.equal(await h.run(`document.querySelector("#doubt-buttons button").textContent`), "13/8");
  await h.run(`document.querySelector("#doubt-buttons").scrollIntoView({ block: "center" })`);
  await fits(h, "one size");
  await both("3-one");
  await h.click("cancel");
  // One press changes the unit, and the page says what speaks against it.
  await step(h, 1);
  await h.run(`document.querySelector('[name="unit"][value="mm"]').click()`);
  assert.deepEqual([await unit(h), await h.text("unit-why")], ["mm", "You chose it. The sizes are fractions, as on a drawing in inches, please check."]);
});
