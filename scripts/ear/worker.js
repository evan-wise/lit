// Runs beside the page and says whether a letter's name was heard. The sound
// stays in memory, and is gone once it has been looked at.
//
// In:  { wasm, model } once, then { id, sound, letter } for each question, where
//      sound is 16,000 samples a second.
// Out: { ready }, then { id, right }.
const RATE = 16000;
// The model learned from adults. A child's voice is higher, so it is also tried
// slowed down, which lowers it to something more like theirs.
const SPEEDS = [1, 1 / 1.15, 1 / 1.3];
const ALSO = { zed: "z" };
let engine;

async function load({ wasm, model }) {
  const vosk = await LoadVosk({ wasmBinary: wasm, print() {}, printErr() {} });
  vosk.SetLogLevel(-1);
  vosk.FS.writeFile("/model.bin", new Uint8Array(model));
  await new Promise((onsuccess, onerror) =>
    vosk.ArchiveHelper.implement({ onsuccess, onerror }).Extract("/model.bin", "/model", true),
  );
  vosk.FS.unlink("/model.bin");
  return { vosk, model: new vosk.Model("/model") };
}

function slowed(sound, speed) {
  const out = new Float32Array(Math.floor(sound.length / speed) - 2);
  for (let i = 0; i < out.length; i++) {
    const at = i * speed;
    const n = Math.floor(at);
    out[i] = sound[n] + (sound[n + 1] - sound[n]) * (at - n);
  }
  return out;
}

function heard({ vosk, model }, sound) {
  const recogniser = new vosk.Recognizer(model, RATE);
  const at = vosk._malloc(sound.length * 4);
  try {
    vosk.HEAPF32.set(sound.map((x) => x * 32768), at / 4);
    // It may settle on part of it early, and then ends with only the rest.
    const early = recogniser.AcceptWaveform(at, sound.length) ? recogniser.Result() : "{}";
    return [early, recogniser.FinalResult()]
      .flatMap((r) => (JSON.parse(r).text ?? "").split(" "))
      .map((w) => ALSO[w] ?? w);
  } finally {
    vosk._free(at);
    recogniser.delete();
  }
}

addEventListener("message", async ({ data }) => {
  if (data.wasm) {
    engine = load(data);
    const ready = await engine.then(() => true, () => false);
    return postMessage({ ready });
  }
  let right = false;
  try {
    const ear = await engine;
    right = SPEEDS.some((s) => heard(ear, slowed(data.sound, s)).includes(data.letter));
  } catch {
    // Not being able to tell is the same as not hearing it.
  }
  postMessage({ id: data.id, right });
});
