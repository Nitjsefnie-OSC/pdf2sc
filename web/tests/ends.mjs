// The browser of a test ends with the test and its profile is deleted, however the test ends (#194): each case here
// starts a small test in a process and a temp folder of its own.
// Usage: node web/tests/ends.mjs <built page> <folder for pictures> [chrome]. Original code, no packages.

import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdir, mkdtemp, readdir, rm, symlink, utimes } from "node:fs/promises";
import { hostname, tmpdir } from "node:os";
import { join } from "node:path";
import { sleep } from "./chrome.mjs";

const chrome = process.argv[4] ?? "google-chrome";
const OPEN = `import { open } from ${JSON.stringify(new URL("chrome.mjs", import.meta.url).href)};
  const page = await open(process.argv[1], process.argv[2]);
  console.log(await page.run("navigator.userAgent"));`;

// Runs `prepare`, then the small test with `more` at its end, then `end` once its Chrome is up. Returns what is left.
async function left({ more = "await new Promise(() => {});", prepare = () => {}, end = () => {} }) {
  const temp = await mkdtemp(join(tmpdir(), "pdf2sc-ends-"));
  try {
    await prepare(temp);
    const env = { ...process.env, TMPDIR: temp, TEMP: temp, TMP: temp };
    const child = spawn(process.execPath, ["--input-type=module", "-e", OPEN + more, chrome, temp],
      { env, detached: true, stdio: ["ignore", "pipe", "inherit"] });
    const gone = new Promise((done) => child.once("exit", done));
    const said = await new Promise((done) => {
      child.stdout.once("data", (d) => done(String(d)));
      gone.then(() => done(""));
    });
    assert.match(said, /Chrome/, "the small test has its browser");
    await end(child);
    await gone;
    const names = async () => (await readdir(temp)).filter((name) => name.startsWith("pdf2sc-smoke-")).sort();
    // A folder that a program still writes in comes back: it has to be gone for a second.
    let quiet = 0;
    for (const stop = Date.now() + 15_000; Date.now() < stop && quiet < 10; await sleep(100)) {
      quiet = (await names()).some((name) => !name.endsWith("-kept")) ? 0 : quiet + 1;
    }
    return await names();
  } finally {
    await rm(temp, { recursive: true, force: true, maxRetries: 10 });
  }
}

assert.deepEqual(await left({ more: "await page.close();" }), [], "closed by the test");
assert.deepEqual(await left({ more: "process.exit(1);" }), [], "the test fails");
assert.deepEqual(await left({ end: (child) => child.kill("SIGKILL") }), [], "the test is killed");
if (process.platform !== "win32") {
  for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) {
    assert.deepEqual(await left({ end: (child) => process.kill(-child.pid, signal) }), [], `${signal} to the test and all it started`);
  }
}

// What an older run left: gone when it is older than an hour and no program uses it.
const old = async (path) => utimes(path, new Date(0), new Date(0));
const kept = await left({
  more: "await page.close();",
  prepare: async (temp) => {
    for (const name of ["old", "old-ended", "old-used-kept", "new-kept"]) await mkdir(join(temp, `pdf2sc-smoke-${name}`, "Default"), { recursive: true });
    // Chrome's own mark in a profile that it uses, on Linux and macOS.
    if (process.platform !== "win32") {
      const ended = spawn(process.execPath, ["-e", ""]);
      await new Promise((done) => ended.once("exit", done));
      await symlink(`${hostname()}-${ended.pid}`, join(temp, "pdf2sc-smoke-old-ended", "SingletonLock"));
      await symlink(`${hostname()}-${process.pid}`, join(temp, "pdf2sc-smoke-old-used-kept", "SingletonLock"));
      await old(join(temp, "pdf2sc-smoke-old-used-kept"));
    }
    for (const name of ["old", "old-ended"]) await old(join(temp, `pdf2sc-smoke-${name}`));
  },
});
assert.deepEqual(kept, ["pdf2sc-smoke-new-kept", "pdf2sc-smoke-old-used-kept"], "folders of older runs");
console.log("ends: Chrome and its folder go with the test, also when it is killed");
