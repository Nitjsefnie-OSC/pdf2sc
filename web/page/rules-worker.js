// Runs the rules of the plugin (plugin/page, as WebAssembly) beside the page, so that no drawing can hold the page up (#152).
// Gets {bytes} once, then {call, text, picture} for each question; answers with JSON, with the bytes of a file, or with null when
// it cannot. Original code.

let rules = null;

self.onmessage = async ({ data: { bytes, call = "answer", text, picture = null } }) => {
  if (bytes) {
    rules = WebAssembly.instantiate(bytes, {}).then(({ instance }) => instance.exports);
    rules.catch(() => {}); // said at the first question
    return;
  }
  try {
    const all = await rules;
    const file = new TextEncoder().encode(text);
    const at = all.room(file.length + (picture?.length ?? 0)) >>> 0; // first: it can move the memory
    new Uint8Array(all.memory.buffer, at, file.length).set(file);
    if (picture) new Uint8Array(all.memory.buffer, at + file.length, picture.length).set(picture);
    const length = all[call](file.length);
    const said = new Uint8Array(all.memory.buffer, all.said() >>> 0, length);
    // A SolidCraft file is a ZIP and begins with PK, JSON with a bracket.
    self.postMessage(said[0] === 0x50 ? said.slice() : new TextDecoder().decode(said));
  } catch {
    self.postMessage(null);
  }
};
