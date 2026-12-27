// Runs the rules of the plugin (plugin/page, as WebAssembly) beside the page, so that no drawing can hold the page up (#152).
// Gets {bytes} once, then {text} for each question; answers with JSON, or null when it cannot. Original code.

let rules = null;

self.onmessage = async ({ data: { bytes, text } }) => {
  if (bytes) {
    rules = WebAssembly.instantiate(bytes, {}).then(({ instance }) => instance.exports);
    rules.catch(() => {}); // said at the first question
    return;
  }
  try {
    const { memory, room, answer, said } = await rules;
    const file = new TextEncoder().encode(text);
    const at = room(file.length) >>> 0; // first: it can move the memory
    new Uint8Array(memory.buffer, at, file.length).set(file);
    const length = answer();
    self.postMessage(new TextDecoder().decode(new Uint8Array(memory.buffer, said() >>> 0, length)));
  } catch {
    self.postMessage(null);
  }
};
