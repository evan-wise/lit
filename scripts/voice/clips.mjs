// What the clips are and how they are saved. Shared by generate.mjs and record.mjs.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { Mp3Encoder } from "@breezystack/lamejs";

const OUT = new URL("../../crates/lit-app/assets/voice/", import.meta.url);
// Full-quality recordings. Not in git: keep your own backup.
const MASTERS = new URL("recordings/", import.meta.url);

export const PROMPTS = {
  hello: "Hello! I'm Wiz.",
  colour: "Which color do you like best?",
  find: "Find",
  find_sound: "Which letter says",
  draw: "Can you draw",
  name_it: "What is this letter called?",
  say_sound: "What sound does this make?",
  starts_with: "Which one starts with",
  blend: "Listen, and find the picture.",
  read: "Read the word. Which picture is it?",
  read_aloud: "Can you read this word out loud?",
  spell: "Can you build the word",
  this_is: "This is",
  it_says: "It says",
  yes: "Yes!",
  great: "You did it!",
  try_again: "Try again.",
  look: "Look, it's this one.",
  story: "Can you read this one? Press a word if you need help.",
  the_end: "The end! You read a whole story!",
  rest: "Time for a rest. See you soon!",
  done: "All done for today. See you tomorrow!",
};

// The word lists live in the Rust source, so read them from there.
const rust = (f) =>
  readFileSync(new URL(`../../crates/lit-core/src/${f}`, import.meta.url), "utf8");
export const keywords = [...rust("letters.rs").matchAll(/ l\('.', "(\w+)"/g)].map((m) => m[1]);
export const words = [...rust("words.rs").matchAll(/ w\("(\w+)"/g)].map((m) => m[1]);
if (keywords.length !== 26 || words.length < 20) throw new Error("could not read word lists");

const storySource = rust("stories.rs").split("pub const STORIES")[1].split("\n];")[0];
export const stories = storySource.split("Story {").slice(1).map((s) => ({
  id: s.match(/id: "(\w+)"/)[1],
  title: s.match(/title: "(.+?)"/)[1],
  pages: [...s.split("pages:")[1].matchAll(/"(.+?)"/g)].map((m) => m[1]),
}));
/** Words said whole, because they cannot be sounded out yet. */
export const whole = [...rust("stories.rs").match(/TAUGHT_WHOLE[^=]+= \[(.+?)\]/)[1].matchAll(/"(\w+)"/g)].map((m) => m[1]);
/** Words only the stories use. */
export const storyWords = [
  ...new Set(stories.flatMap((s) => [s.title, ...s.pages]).join(" ").toLowerCase().match(/[a-z]+/g)),
].filter((w) => !words.includes(w));
if (stories.length < 3 || whole.length < 3) throw new Error("could not read the stories");

export const isRecorded = (name) => existsSync(new URL(`${name}.wav`, MASTERS));

/** Cuts the silence from both ends, judging silence by the quietest part. */
function trim(audio, rate) {
  const frame = Math.round(rate * 0.01);
  const level = [];
  for (let i = 0; i + frame <= audio.length; i += frame)
    level.push(Math.sqrt(audio.slice(i, i + frame).reduce((t, x) => t + x * x, 0) / frame));
  const sorted = level.toSorted((a, b) => a - b);
  const floor = sorted[Math.floor(sorted.length * 0.1)] ?? 0;
  const top = sorted.at(-1) ?? 0;
  if (top < 0.003) throw new Error("That was silent. Check the microphone.");
  const loud = (x) => x > Math.min(Math.max(floor * 3, top * 0.03), top * 0.5);
  const start = Math.max(0, level.findIndex(loud) - 5) * frame;
  const end = Math.min(level.length, level.findLastIndex(loud) + 12) * frame;
  return audio.slice(start, end);
}

/** Trims, evens out the volume and writes the clip the app plays. */
export function save(name, audio, rate) {
  const cut = trim(audio, rate);
  const peak = cut.reduce((m, x) => Math.max(m, Math.abs(x)), 0.01);
  const pcm = Int16Array.from(cut, (x) => (x / peak) * 0.85 * 32767);
  const enc = new Mp3Encoder(1, rate, 64);
  mkdirSync(OUT, { recursive: true });
  writeFileSync(
    new URL(`${name}.mp3`, OUT),
    Buffer.concat([enc.encodeBuffer(pcm), enc.flush()].map((b) => Buffer.from(b))),
  );
  return +(cut.length / rate).toFixed(2);
}

/** Keeps the untouched recording as a 16-bit mono WAV. */
export function saveMaster(name, audio, rate) {
  const b = Buffer.alloc(44 + audio.length * 2);
  b.write("RIFF", 0);
  b.writeUInt32LE(36 + audio.length * 2, 4);
  b.write("WAVEfmt ", 8);
  b.writeUInt32LE(16, 16);
  b.writeUInt16LE(1, 20);
  b.writeUInt16LE(1, 22);
  b.writeUInt32LE(rate, 24);
  b.writeUInt32LE(rate * 2, 28);
  b.writeUInt16LE(2, 32);
  b.writeUInt16LE(16, 34);
  b.write("data", 36);
  b.writeUInt32LE(audio.length * 2, 40);
  audio.forEach((x, i) =>
    b.writeInt16LE(Math.round(Math.max(-1, Math.min(1, x)) * 32767), 44 + i * 2),
  );
  mkdirSync(MASTERS, { recursive: true });
  writeFileSync(new URL(`${name}.wav`, MASTERS), b);
}
