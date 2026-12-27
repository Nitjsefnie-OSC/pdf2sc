// The script of the page "Send a drawing", served by the Worker (send/src/worker.js). It opens the form only when the
// Worker says that sending is open. Texts go into the page with textContent only. Original code; Cloudflare's public
// documentation of Turnstile.

const $ = (id) => document.getElementById(id);
const MAX_FILE = 25 * 1024 * 1024;
const TURNSTILE = "https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit";
let robot = null; // the widget of Turnstile
let token = "";

function say(id, text, look = "") {
  $(id).textContent = text;
  $(id).className = `result ${look}`;
}

async function call(path, options) {
  let response;
  try {
    response = await fetch(path, options);
  } catch {
    throw new Error("No connection. Please try again.");
  }
  const body = await response.json().catch(() => ({}));
  if (!response.ok) throw new Error(body.error ?? "Something went wrong. Please try again later.");
  return body;
}
const post = (path, body) => call(path, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(body) });

function button(place, text) {
  const b = document.createElement("button");
  b.type = "submit";
  b.className = "main";
  b.textContent = text;
  $(place).append(b);
  return b;
}

// What is still missing, in words, and the field to go to.
function missing() {
  const [drawing, step] = [$("drawing").files[0], $("step").files[0]];
  if (!drawing) return ["Choose a drawing first.", $("drawing")];
  for (const [file, field] of [[drawing, $("drawing")], [step, $("step")]]) {
    if (file && file.size > MAX_FILE) return ["This file is larger than 25 MB.", field];
    if (file && !file.size) return ["This file is empty.", field];
  }
  if (!document.querySelector("[name=choice]:checked")) return ["Choose first: private or public.", document.querySelector("[name=choice]")];
  if (!$("may-share").checked) return ["Say first that you may share this drawing.", $("may-share")];
  if (!token) return ["The check against robots is not done yet. Please wait a moment and press again.", null];
  return null;
}

async function send() {
  const [drawing, step] = [$("drawing").files[0], $("step").files[0]];
  const files = { drawing: drawing.size, ...(step && { step: step.size }) };
  const { code } = await post("api/send", {
    choice: document.querySelector("[name=choice]:checked").value,
    mayShare: true,
    note: $("note").value,
    contact: $("contact").value,
    files,
    token,
  });
  try {
    for (const [role, file] of [["drawing", drawing], ["step", step]]) {
      if (file) await call(`api/file/${role}`, { method: "PUT", headers: { "x-code": code }, body: file });
    }
  } catch (e) {
    // What came in half is deleted now; when that fails too, the Worker does it within two days.
    await post("api/delete", { code }).catch(() => {});
    throw e;
  }
  return code;
}

async function onSend(event) {
  event.preventDefault();
  const open = missing();
  if (open) {
    say("send-status", open[0], "bad");
    open[1]?.focus();
    return;
  }
  say("send-status", "Sending. Please keep this page open.");
  $("send-fields").disabled = true;
  try {
    const code = await send();
    $("code").textContent = code.match(/.{4}/g).join("-");
    say("send-status", "");
    $("send").reset();
    $("send").hidden = true;
    $("sent").hidden = false;
    $("sent-title").focus();
  } catch (e) {
    say("send-status", e.message, "bad");
  }
  $("send-fields").disabled = false;
  // A token is good for one sending.
  token = "";
  globalThis.turnstile?.reset(robot);
}

async function onDelete(event) {
  event.preventDefault();
  $("delete-fields").disabled = true;
  say("delete-status", "Deleting.");
  try {
    await post("api/delete", { code: $("delete-code").value });
    $("delete-code").value = "";
    say("delete-status", "It is deleted.", "good");
  } catch (e) {
    say("delete-status", e.message, "bad");
  }
  $("delete-fields").disabled = false;
}

function showRobotCheck(sitekey) {
  const script = document.createElement("script");
  script.src = TURNSTILE;
  script.onload = () => {
    robot = globalThis.turnstile.render("#robot", {
      sitekey,
      action: "send",
      callback: (t) => { token = t; },
      "expired-callback": () => { token = ""; },
    });
  };
  script.onerror = () => say("send-status", "The check against robots did not load, so nothing can be sent. A blocker in your browser can be the reason.", "bad");
  document.head.append(script);
}

const state = await call("api/open").catch(() => null);
if (state) {
  button("delete-place", "Delete it");
  $("delete").addEventListener("submit", onDelete);
  $("delete-fields").disabled = false;
}
if (state?.open) {
  $("closed").hidden = true;
  button("send-place", "Send the drawing");
  $("send").addEventListener("submit", onSend);
  $("send-fields").disabled = false;
  showRobotCheck(state.sitekey);
} else {
  $("closed").textContent = state ? "Sending is closed at the moment. A drawing that you sent can still be deleted below." : "This page has no connection to its storage. Please try again later.";
}
$("copy").addEventListener("click", async () => {
  const done = await navigator.clipboard.writeText($("code").textContent).then(() => true, () => false);
  $("copy").textContent = done ? "Copied" : "Could not copy: please write it down";
});
$("again").addEventListener("click", () => {
  $("sent").hidden = true;
  $("code").textContent = "";
  $("copy").textContent = "Copy the code";
  $("send").hidden = false;
  $("drawing").focus();
});
document.documentElement.dataset.ready = "yes";
