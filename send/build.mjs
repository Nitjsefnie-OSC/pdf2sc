// Makes the page of the Worker from web/page/send.html: the same page with its script, and with a policy that allows
// requests to the Worker itself and the robot check of Cloudflare. Original code, no packages.
// Usage: node send/build.mjs <out folder>. wrangler runs it by itself (wrangler.jsonc).

import { copyFile, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";

const web = new URL("../web/page/", import.meta.url);
const CHECK = "https://challenges.cloudflare.com";
const POLICY = `default-src 'none'; script-src 'self' ${CHECK}; frame-src ${CHECK}; connect-src 'self'; style-src 'self'; img-src 'self'; form-action 'none'; base-uri 'none'`;

export async function build(out) {
  let html = await readFile(new URL("send.html", web), "utf8");
  const swap = (from, to) => {
    if (html.split(from).length !== 2) throw new Error(`send.html must have this once: ${from}`);
    html = html.replace(from, () => to);
  };
  const policy = html.match(/http-equiv="Content-Security-Policy" content="([^"]*)"/)?.[1];
  swap(policy, POLICY);
  swap("</body>", '<script type="module" src="send.js"></script>\n</body>');
  await rm(out, { recursive: true, force: true });
  await mkdir(out, { recursive: true });
  await writeFile(join(out, "index.html"), html);
  for (const name of ["style.css", "icon.svg"]) await copyFile(new URL(name, web), join(out, name));
  await copyFile(new URL("page/send.js", import.meta.url), join(out, "send.js"));
  // No other site can put the page in a frame, which a <meta> tag cannot say.
  await writeFile(join(out, "_headers"), `/*\n  Content-Security-Policy: ${POLICY}; frame-ancestors 'none'\n  X-Content-Type-Options: nosniff\n  Referrer-Policy: no-referrer\n`);
}

if (process.argv[2]) await build(resolve(process.argv[2]));
