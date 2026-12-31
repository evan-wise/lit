// The app's voice: plays clips, and records a grown-up's own to use instead.
//
// Handed the folder of built-in clips. Recordings are kept in
// this device's own database and go nowhere else.
const voice = (folder) => {
  const RATE = 48000;
  const LONGEST = RATE * 30;

  const store = async (mode, act) => {
    const db = await new Promise((done, fail) => {
      const opening = indexedDB.open("lit-voice", 1);
      opening.onupgradeneeded = () => opening.result.createObjectStore("takes");
      opening.onsuccess = () => done(opening.result);
      opening.onerror = () => fail(opening.error);
    });
    try {
      return await new Promise((done, fail) => {
        const deal = db.transaction("takes", mode);
        const asked = act(deal.objectStore("takes"));
        deal.oncomplete = () => done(asked?.result);
        deal.onerror = deal.onabort = () => fail(deal.error);
      });
    } finally {
      db.close();
    }
  };

  // Every recording, at hand from the start so that speaking never has to wait.
  const mine = new Map();
  const ready = (async () => {
    const names = await store("readonly", (s) => s.getAllKeys());
    const takes = await store("readonly", (s) => s.getAll());
    names.forEach((name, i) => mine.set(name, takes[i]));
  })().catch(() => {}); // Without a database, the built-in voice still works.

  let playing;
  let turn = 0;
  const hush = () => {
    turn++;
    playing?.pause();
    window.litDevice?.hush();
    window.speechSynthesis?.cancel();
  };
  /** Says something in the device's own voice, for what has no clip. Only with a voice
   *  that is on the device, as names go nowhere else. Returns whether it could. */
  const aloud = (text) => {
    if (window.litDevice) return window.litDevice.say(text);
    const voices = window.speechSynthesis?.getVoices() ?? [];
    const own = voices.find((v) => v.localService && v.lang.startsWith("en"));
    if (!own) return false;
    const speech = new SpeechSynthesisUtterance(text);
    speech.voice = own;
    speech.rate = 0.85;
    window.speechSynthesis.speak(speech);
    return true;
  };
  // Some browsers only start to look for voices once asked.
  window.speechSynthesis?.getVoices();
  /** Plays sounds one after another, stopping anything already playing. */
  const play = async (sounds) => {
    hush();
    const now = turn;
    for (const find of sounds) {
      const sound = await find().catch(() => null);
      if (turn !== now) return;
      if (!sound) continue;
      const clip = (playing = new Audio(URL.createObjectURL(sound)));
      await new Promise((next) => {
        clip.onended = clip.onerror = clip.onpause = next;
        clip.play().catch(next);
      });
      // Not at once: a clip stopped early may still be loading.
      setTimeout(() => URL.revokeObjectURL(clip.src), 10000);
      if (turn !== now) return;
    }
  };
  // Fetched whole, because browsers ask for audio in pieces and an offline copy
  // can only answer with all of it.
  const builtIn = async (name) => (await fetch(`${folder}/${name}.mp3`)).blob();
  const find = (name) => async () => {
    await ready;
    return mine.get(name) ?? builtIn(name);
  };
  /** A short mark of what is in a clip (FNV-1a). */
  const mark = async (name) => {
    const bytes = new Uint8Array(await (await builtIn(name)).arrayBuffer());
    let hash = 0x811c9dc5;
    for (const byte of bytes) hash = Math.imul(hash ^ byte, 0x01000193);
    return (hash >>> 0).toString(16);
  };

  /** Cuts the silence from both ends, judging silence by the quietest part. */
  const trim = (audio) => {
    const frame = RATE / 100;
    const level = [];
    for (let i = 0; i + frame <= audio.length; i += frame)
      level.push(
        Math.sqrt(
          audio.subarray(i, i + frame).reduce((t, x) => t + x * x, 0) / frame,
        ),
      );
    const sorted = [...level].sort((a, b) => a - b);
    const floor = sorted[Math.floor(sorted.length * 0.1)] ?? 0;
    const top = sorted.at(-1) ?? 0;
    if (top < 0.003) return null;
    const loud = (x) =>
      x > Math.min(Math.max(floor * 3, top * 0.03), top * 0.5);
    const start = Math.max(0, level.findIndex(loud) - 5) * frame;
    const end =
      Math.min(
        level.length,
        level.length - [...level].reverse().findIndex(loud) + 11,
      ) * frame;
    return audio.subarray(start, end);
  };

  /** A 16-bit mono WAV, with the loudest moment always equally loud. */
  const wav = (audio, peak) => {
    const bytes = new DataView(new ArrayBuffer(44 + audio.length * 2));
    const text = (at, s) =>
      [...s].forEach((c, i) => bytes.setUint8(at + i, c.charCodeAt(0)));
    text(0, "RIFF");
    bytes.setUint32(4, 36 + audio.length * 2, true);
    text(8, "WAVEfmt ");
    bytes.setUint32(16, 16, true);
    bytes.setUint16(20, 1, true);
    bytes.setUint16(22, 1, true);
    bytes.setUint32(24, RATE, true);
    bytes.setUint32(28, RATE * 2, true);
    bytes.setUint16(32, 2, true);
    bytes.setUint16(34, 16, true);
    text(36, "data");
    bytes.setUint32(40, audio.length * 2, true);
    audio.forEach((x, i) =>
      bytes.setInt16(44 + i * 2, (x / peak) * 0.85 * 32767, true),
    );
    return new Blob([bytes], { type: "audio/wav" });
  };

  // The open microphone, what it has heard since recording began, and the take
  // waiting to be kept.
  let mic = null;
  let pieces = null;
  let take = null;
  // How loud it has just been, for the meter.
  let loud = 0;
  // Counts up whenever the microphone is let go, to notice that while it opens.
  let visit = 0;

  const close = () => {
    visit++;
    mic?.stream.getTracks().forEach((t) => t.stop());
    mic?.ctx.close();
    mic = pieces = take = null;
  };
  const open = async () => {
    const now = visit;
    const stream = await navigator.mediaDevices.getUserMedia({
      audio: {
        channelCount: 1,
        echoCancellation: false,
        noiseSuppression: false,
        autoGainControl: false,
      },
    });
    const ctx = new AudioContext({ sampleRate: RATE });
    const let_go = () => {
      stream.getTracks().forEach((t) => t.stop());
      ctx.close();
    };
    try {
      const code = `registerProcessor("tape", class extends AudioWorkletProcessor {
        process([[sound]]) { if (sound) this.port.postMessage(sound.slice()); return true; }
      })`;
      const url = URL.createObjectURL(
        new Blob([code], { type: "text/javascript" }),
      );
      await ctx.audioWorklet.addModule(url);
      URL.revokeObjectURL(url);
      await ctx.resume();
    } catch (e) {
      let_go();
      throw e;
    }
    if (visit !== now) {
      let_go();
      return;
    }
    const tape = new AudioWorkletNode(ctx, "tape", { numberOfOutputs: 0 });
    tape.port.onmessage = ({ data }) => {
      if (!pieces) return;
      if (pieces.length * data.length < LONGEST) pieces.push(data);
      loud = Math.max(
        data.reduce((m, x) => Math.max(m, Math.abs(x)), 0),
        loud * 0.99,
      );
      document
        .querySelector(".level")
        ?.style.setProperty("--loud", Math.min(1, loud * 1.4));
    };
    ctx.createMediaStreamSource(stream).connect(tape);
    mic = { stream, ctx };
  };
  // Nothing goes on listening while the app is out of sight.
  document.addEventListener(
    "visibilitychange",
    () => document.hidden && close(),
  );

  // Nor does it go on talking.
  document.addEventListener(
    "visibilitychange",
    () => document.hidden && hush(),
  );

  return {
    hush,
    say: (names) => play(names.map(find)),
    async name(clip, text, letters) {
      hush();
      const now = turn;
      await ready;
      if (turn !== now) return;
      if (mine.has(clip)) play([find(clip)]);
      else if (!aloud(text)) play(letters.map(find));
    },
    builtIn: (name) => play([() => builtIn(name)]),
    marks: async (names) =>
      Object.fromEntries(
        await Promise.all(names.map(async (n) => [n, await mark(n)])),
      ),

    /** Starts recording. Says whether the microphone may be used. */
    async record() {
      hush();
      take = null;
      if (mic?.stream.getTracks().some((t) => t.readyState === "ended"))
        close();
      try {
        if (!mic) await open();
      } catch {
        return false;
      }
      loud = 0;
      if (mic) pieces = [];
      return true;
    },
    /** Stops, plays the take back, and says how loud it was. */
    async stop() {
      // A little extra, so that the end of the sound is never cut off.
      await new Promise((r) => setTimeout(r, 200));
      if (!pieces) return "Nothing";
      const all = new Float32Array(pieces.reduce((n, p) => n + p.length, 0));
      let at = 0;
      for (const piece of pieces) {
        all.set(piece, at);
        at += piece.length;
      }
      pieces = null;
      const audio = trim(all);
      if (!audio) return "Nothing";
      const peak = audio.reduce((m, x) => Math.max(m, Math.abs(x)), 0);
      take = wav(audio, peak);
      play([async () => take]);
      return peak > 0.98 ? "TooLoud" : peak < 0.05 ? "Quiet" : "Good";
    },
    hear: () => take && play([async () => take]),
    /** Keeps the take as this clip from now on. */
    async keep(name) {
      const kept = take;
      if (!kept) return false;
      try {
        await store("readwrite", (s) => s.put(kept, name));
      } catch {
        return false;
      }
      mine.set(name, kept);
      if (take === kept) take = null;
      // Asks the browser not to clear this when it is short of space.
      navigator.storage?.persist?.();
      return true;
    },
    drop: () => {
      hush();
      take = null;
    },
    close: () => {
      hush();
      close();
    },
    recorded: async () => {
      await ready;
      return [...mine.keys()];
    },
    /** One recording as base64, for scripts/voice/pull.mjs. */
    copy: (name) =>
      new Promise((done) => {
        const reader = new FileReader();
        reader.onload = () => done(reader.result.split(",")[1]);
        reader.readAsDataURL(mine.get(name));
      }),
    /** Goes back to the built-in voice, for one clip or for all. */
    async forget(name) {
      try {
        await store("readwrite", (s) => (name ? s.delete(name) : s.clear()));
      } catch {
        return false;
      }
      name ? mine.delete(name) : mine.clear();
      return true;
    },
  };
};
