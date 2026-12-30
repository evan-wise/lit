// What the clips are and how they are saved. Shared by generate.mjs and pull.mjs.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { Mp3Encoder } from "@breezystack/lamejs";

export const OUT = new URL(
  "../../crates/lit-app/assets/voice/",
  import.meta.url,
);
// Full-quality recordings. Not in git: keep your own backup.
const MASTERS = new URL("recordings/", import.meta.url);

/** Every clip, from `crates/lit-core/src/clips.rs`: its name, group, text and hint. */
export const clips = JSON.parse(
  execFileSync("cargo", ["run", "-q", "-p", "lit-core", "--example", "clips"], {
    cwd: new URL("../../", import.meta.url),
  }),
);

export const isRecorded = (name) => existsSync(new URL(`${name}.wav`, MASTERS));

/** Cuts the silence from both ends, judging silence by the quietest part. */
function trim(audio, rate) {
  const frame = Math.round(rate * 0.01);
  const level = [];
  for (let i = 0; i + frame <= audio.length; i += frame)
    level.push(
      Math.sqrt(
        audio.slice(i, i + frame).reduce((t, x) => t + x * x, 0) / frame,
      ),
    );
  const sorted = level.toSorted((a, b) => a - b);
  const floor = sorted[Math.floor(sorted.length * 0.1)] ?? 0;
  const top = sorted.at(-1) ?? 0;
  if (top < 0.003) throw new Error("That was silent. Check the microphone.");
  const loud = (x) => x > Math.min(Math.max(floor * 3, top * 0.03), top * 0.5);
  const start = Math.max(0, level.findIndex(loud) - 5) * frame;
  const end = Math.min(level.length, level.findLastIndex(loud) + 12) * frame;
  return audio.slice(start, end);
}

/** Trims, evens out the volume and writes the clip the app plays. A moment of quiet
 *  goes round it, as some devices swallow the very start of a sound. */
export function save(name, audio, rate) {
  const bare = trim(audio, rate);
  const quiet = Math.round(rate * 0.06);
  const cut = new Float32Array(bare.length + quiet * 3);
  cut.set(bare, quiet);
  const peak = cut.reduce((m, x) => Math.max(m, Math.abs(x)), 0.01);
  const pcm = Int16Array.from(cut, (x) => (x / peak) * 0.85 * 32767);
  const enc = new Mp3Encoder(1, rate, 64);
  mkdirSync(OUT, { recursive: true });
  writeFileSync(
    new URL(`${name}.mp3`, OUT),
    Buffer.concat(
      [enc.encodeBuffer(pcm), enc.flush()].map((b) => Buffer.from(b)),
    ),
  );
  return +(cut.length / rate).toFixed(2);
}

/** Keeps a recording as it is, as a WAV file. */
export function saveMaster(name, wav) {
  mkdirSync(MASTERS, { recursive: true });
  writeFileSync(new URL(`${name}.wav`, MASTERS), wav);
}

/** Reads a 16-bit mono WAV. */
export function readWav(bytes) {
  const v = new DataView(Uint8Array.from(bytes).buffer);
  const audio = new Float32Array((v.byteLength - 44) >> 1);
  for (let i = 0; i < audio.length; i++)
    audio[i] = v.getInt16(44 + i * 2, true) / 32768;
  return { audio, sampling_rate: v.getUint32(24, true) };
}
