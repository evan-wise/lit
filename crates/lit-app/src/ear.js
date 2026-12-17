// Wiz's own speech model, run in a worker so the page stays lively.
//
// A function that is handed the folder the model is in. See scripts/ear.
(folder) => {
  const RATE = 16000;
  let worker;

  // The page fetches everything, because a worker on Android may not be able to
  // reach the app's own files.
  const start = async () => {
    const get = async (file) => {
      const reply = await fetch(`${folder}/${file}`);
      if (!reply.ok) throw new Error(`${file}: ${reply.status}`);
      return reply.arrayBuffer();
    };
    const files = ["vosk.wasm", "model.bin", "worker.js"].map(get);
    const [wasm, model, code] = await Promise.all(files);
    const url = URL.createObjectURL(new Blob([code], { type: "text/javascript" }));
    const started = new Worker(url);
    const waiting = new Map();
    const reply = (id, message, transfer) =>
      new Promise((done, fail) => {
        waiting.set(id, done);
        started.addEventListener("error", fail, { once: true });
        started.postMessage(message, transfer);
      });
    started.onmessage = ({ data }) => {
      waiting.get(data.id)?.(data);
      waiting.delete(data.id);
    };
    const { ready } = await reply(undefined, { wasm, model }, [wasm, model]);
    URL.revokeObjectURL(url);
    if (!ready) throw new Error("the model did not start");
    let count = 0;
    return (sound, letter) => reply(++count, { id: count, sound, letter }, [sound.buffer]);
  };
  const ask = () => {
    worker ??= start();
    // A failed start may be tried again.
    worker.catch(() => (worker = undefined));
    return worker;
  };

  return {
    RATE,
    ready: () => ask().then(() => true, () => false),

    /** Keeps what the microphone hears, in memory, until it is thrown away. */
    async record(source) {
      const code = `registerProcessor("tape", class extends AudioWorkletProcessor {
        process([[sound]]) { if (sound) this.port.postMessage(sound.slice()); return true; }
      })`;
      const url = URL.createObjectURL(new Blob([code], { type: "text/javascript" }));
      await source.context.audioWorklet.addModule(url);
      URL.revokeObjectURL(url);
      const tape = new AudioWorkletNode(source.context, "tape", { numberOfOutputs: 0 });
      const pieces = [];
      let from = 0;
      tape.port.onmessage = ({ data }) => pieces.push(data);
      source.connect(tape);
      const length = () => pieces.reduce((n, p) => n + p.length, 0);
      return {
        /** The voice begins about now. What came before is only the room. */
        mark: () => (from = Math.max(0, length() - RATE * 0.5)),
        sound() {
          const all = new Float32Array(length());
          let at = 0;
          for (const piece of pieces) {
            all.set(piece, at);
            at += piece.length;
          }
          return all.slice(from);
        },
      };
    },

    /** Whether the letter's name was heard. Not being sure means no. */
    async hears(sound, letter) {
      const slow = new Promise((r) => setTimeout(r, 8000));
      const answer = ask().then((question) => question(sound, letter));
      return (await Promise.race([answer, slow]).catch(() => null))?.right ?? false;
    },
  };
}
