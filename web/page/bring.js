// The ways a drawing comes to the page (#2, #29): chosen, dropped, or pasted with the keys or a button. The
// clipboard is read only when the person pastes. Public source: W3C Clipboard API and events. Original code.

import { NAMES } from "./pictures.js";
import { $, say } from "./work.js";

const NOTHING = "There is no picture in the clipboard. Take a screenshot or copy a picture, then paste again.";

// Browsers call each pasted picture image.png.
const named = (blob) => (blob.name && !/^image\.\w+$/.test(blob.name) ? blob
  : new File([blob], `pasted picture.${blob.type.split("/")[1] || "png"}`, { type: blob.type }));

async function fromButton(open) {
  let picture = null;
  try {
    // The same picture may lie there in several kinds: PNG first, then what the page opens, then the rest.
    const rank = (type) => (type === "image/png" ? 0 : type.slice(6) in NAMES ? 1 : 2);
    const all = (await navigator.clipboard.read()).flatMap((item) => item.types.filter((t) => t.startsWith("image/")).map((type) => ({ item, type })));
    const [best] = all.sort((a, b) => rank(a.type) - rank(b.type));
    if (best) picture = await best.item.getType(best.type);
  } catch {
    return say("The browser did not hand over what is in the clipboard. Press again and allow it, or save the picture and choose its file above.", true);
  }
  return picture ? open([named(picture)], true) : say(NOTHING, true);
}

// `open(files, pasted)` opens them.
export function startBring(open) {
  $("file").onchange = () => {
    open([...$("file").files]);
    $("file").value = "";
  };
  addEventListener("dragover", (e) => {
    e.preventDefault();
    $("drop").classList.add("over");
  });
  addEventListener("dragleave", (e) => {
    if (!e.relatedTarget) $("drop").classList.remove("over");
  });
  addEventListener("drop", (e) => {
    e.preventDefault();
    $("drop").classList.remove("over");
    if ($("ask").open) return undefined;
    const files = [...e.dataTransfer.files];
    // From another web page often only the address of a picture comes, and this page requests nothing.
    if (!files.length) return say("No file came with this. If it is a picture on a web page, copy the picture and paste it here, or save it and drop its file.", true);
    return open(files);
  });
  addEventListener("paste", (e) => {
    if ($("ask").open) return undefined;
    const files = [...(e.clipboardData?.files ?? [])];
    // Text goes into the field that has the focus, as everywhere.
    const typing = e.target.matches?.('textarea, input[type="text"], input[type="number"]');
    if (typing && (!files.length || e.clipboardData.types.includes("text/plain"))) return undefined;
    e.preventDefault();
    return files.length ? open(files.map(named), true) : say(NOTHING, true);
  });
  $("paste").hidden = !navigator.clipboard?.read;
  $("paste").onclick = () => fromButton(open);
}
