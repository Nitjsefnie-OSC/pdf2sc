// The script of the page "Send a drawing", served by the Worker (send/src/worker.js). It opens the form only when the
// Worker says that sending is open. Texts go into the page with textContent only. Original code; Cloudflare's public
// documentation of Turnstile.

const $ = (id) => document.getElementById(id);
const MAX_FILE = 25 * 1024 * 1024;
const TURNSTILE = "https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit";
let robot = null; // the widget of Turnstile
let token = "";
let robotFailed = false;
const ROBOT_FAILED = "The check against robots does not work here, so nothing can be sent. Load this page again, switch off a blocker for it, or use another browser or network.";

function say(id, text, look = "") {
  $(id).textContent = text;
  $(id).className = `result ${look}`;
}

const LATER = "Something went wrong. Please try again later.";
const failed = (text, status) => Object.assign(new Error(text), { status }); // status 0: nobody knows what arrived

async function call(path, options) {
  let response;
  try {
    response = await fetch(path, options);
  } catch {
    throw failed("No connection. Please try again.", 0);
  }
  // An answer without JSON is not one of the Worker (a portal of a network, or cut off): it says nothing for sure.
  const body = await response.json().catch(() => null);
  if (!body) throw failed(LATER, 0);
  if (!response.ok) throw failed(body.error ?? LATER, response.status);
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
  if (!token && robotFailed) return [ROBOT_FAILED, null];
  if (!token) return ["The check against robots is not done yet. Please wait a moment and press again.", null];
  return null;
}

// Before any file goes up: the person has the code, whatever happens after this.
function showCode(code) {
  $("code").textContent = code.match(/.{4}/g).join("-");
  $("copy").textContent = "Copy the code";
  $("sent-title").textContent = "Your code to delete it";
  $("again").hidden = true;
  $("send").hidden = true;
  $("sent").hidden = false;
  $("sent-title").focus();
}

function showForm() {
  $("sent").hidden = true;
  $("code").textContent = "";
  $("send").hidden = false;
}

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

// Without this the Worker deletes all in the next night. It is asked again when its answer is lost.
async function confirm(code) {
  for (const pause of [1000, 3000, 0]) {
    try {
      return await post("api/confirm", { code });
    } catch (e) {
      if (!pause || (e.status > 0 && e.status < 500)) throw e;
      await sleep(pause);
    }
  }
}

// True only when the Worker itself says that nothing is there: deleted now, or not known (any more).
const isGone = (code) => post("api/delete", { code }).then(() => true, (e) => e.status === 404);

// Gives the code, and whether the Worker said that all arrived. Throws when nothing is kept.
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
  }).catch((e) => {
    if (!e.status) e.message += " If your note arrived without the drawing, it is deleted in the next night.";
    throw e;
  });
  showCode(code);
  try {
    for (const [role, file] of [["drawing", drawing], ["step", step]]) {
      if (file) await call(`api/file/${role}`, { method: "PUT", headers: { "x-code": code }, body: file });
    }
    await confirm(code);
  } catch (e) {
    if (!(await isGone(code))) return { code, sure: false };
    e.message += " Nothing was kept.";
    throw e;
  }
  return { code, sure: true };
}

function arrived() {
  say("send-status", "");
  $("sent-title").textContent = "Thank you, it has arrived";
  $("send").reset();
}

// The connection broke and the delete was not confirmed. The code stays in sight, and is ready in the field to delete.
function unsure(code) {
  say("send-status", "The connection broke, so we do not know whether your drawing arrived. If the sending was not finished, it is deleted in the next night. To be sure, write down the code, and press \"Delete it\" below when you have a connection again.", "bad");
  $("sent-title").textContent = "It may have arrived: your code to delete it";
  $("delete-code").value = code;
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
    const { code, sure } = await send();
    if (sure) arrived();
    else unsure(code);
    $("again").hidden = false;
    $("sent-title").focus();
  } catch (e) {
    showForm(); // with all that was typed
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
    // The code in sight is worth nothing any more when it was the one.
    const plain = (text) => text.toLowerCase().replace(/[\s-]/g, "");
    if ($("code").textContent && plain($("code").textContent) === plain($("delete-code").value)) {
      say("send-status", "");
      showForm();
    }
    $("delete-code").value = "";
    say("delete-status", "It is deleted.", "good");
  } catch (e) {
    say("delete-status", e.message, "bad");
  }
  $("delete-fields").disabled = false;
}

function noRobotCheck() {
  token = "";
  robotFailed = true;
  if (!$("send").hidden && !$("send-fields").disabled) say("send-status", ROBOT_FAILED, "bad");
  return true; // it is dealt with, so nothing more goes to the console
}

function showRobotCheck(sitekey) {
  const script = document.createElement("script");
  script.src = TURNSTILE;
  script.onload = () => {
    robot = globalThis.turnstile.render("#robot", {
      sitekey,
      action: "send",
      callback: (t) => {
        token = t;
        robotFailed = false;
        if ($("send-status").textContent === ROBOT_FAILED) say("send-status", "");
      },
      "expired-callback": () => { token = ""; },
      // Turnstile tries again by itself. Until that works, the person reads what else can be done.
      "error-callback": noRobotCheck,
      "unsupported-callback": noRobotCheck,
    });
  };
  script.onerror = noRobotCheck;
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
  say("send-status", "");
  showForm();
  $("drawing").focus();
});
document.documentElement.dataset.ready = "yes";
