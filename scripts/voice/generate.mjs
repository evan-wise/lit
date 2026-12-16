// Generates the placeholder voice clips into crates/lit-app/assets/voice.
// Needs Node and, the first time, a download of about 330 MB.
//
// Two engines, each for what it does well:
//  - Kokoro for names, words and prompts. Given a lone word it adds a stray vowel
//    in front, so each word is spoken after another sentence and cut out.
//  - espeak-ng for single sounds and stretched words. It sounds robotic but says
//    exactly the sound asked for, where Kokoro turns "s" into "uh-s-uh".
//
//   cd scripts/voice && npm install && npm run generate
//
// Clips recorded with record.mjs are never overwritten.
import { KokoroTTS } from "kokoro-js";
import text2wav from "text2wav";
import { PROMPTS, isRecorded, keywords, save as write, stories, storyWords, whole, words } from "./clips.mjs";

const VOICE = "af_heart";

// Letter names as phonemes, so that "a" is never read as the word "a".
const NAMES = {
  a: "ˈA",
  b: "bˈi",
  c: "sˈi",
  d: "dˈi",
  e: "ˈi",
  f: "ˈɛf",
  g: "ʤˈi",
  h: "ˈAʧ",
  i: "ˈI",
  j: "ʤˈA",
  k: "kˈA",
  l: "ˈɛl",
  m: "ˈɛm",
  n: "ˈɛn",
  o: "ˈO",
  p: "pˈi",
  q: "kjˈu",
  r: "ˈɑɹ",
  s: "ˈɛs",
  t: "tˈi",
  u: "jˈu",
  v: "vˈi",
  w: "dˈʌbᵊljˌu",
  x: "ˈɛks",
  y: "wˈI",
  z: "zˈi",
};
// espeak-ng phoneme codes. Sounds that can be held are repeated to lengthen them.
const SOUNDS = {
  a: "a::a::",
  b: "b",
  c: "k",
  d: "d",
  e: "E::E::",
  f: "f::f::",
  g: "g",
  h: "h",
  i: "I::I::",
  j: "dZ",
  k: "k",
  l: "l::l::l::",
  m: "m::m::m::",
  n: "n::n::n::",
  o: "0::0::",
  p: "p",
  q: "kw",
  r: "r::r::r::",
  s: "s::s::",
  t: "t",
  u: "V::V::",
  v: "v::v::v::",
  w: "w",
  x: "ks",
  y: "j",
  z: "z::z::",
};

const stretch = (w) => [...w].map((c) => SOUNDS[c]).join("");

/** Keeps what follows the last real pause. */
function lastPhrase(audio, rate) {
  const frame = Math.round(rate * 0.01);
  const loud = [];
  for (let i = 0; i + frame <= audio.length; i += frame) {
    let sum = 0;
    for (let j = i; j < i + frame; j++) sum += audio[j] * audio[j];
    loud.push(Math.sqrt(sum / frame) > 0.006);
  }
  let i = loud.lastIndexOf(true);
  for (let quiet = 0; i > 0 && quiet < 18; i--) quiet = loud[i] ? 0 : quiet + 1;
  if (i <= 0) throw new Error("no pause found");
  return audio.slice((i + 10) * frame);
}

/** Keeps only the start of a sound, to leave out most of the trailing vowel. */
function clip(audio, rate, secs) {
  const start = audio.findIndex((x) => Math.abs(x) > 0.02);
  const out = audio.slice(start, start + Math.round(rate * secs));
  const tail = out.length >> 1;
  for (let i = 0; i < tail; i++) out[out.length - 1 - i] *= i / tail;
  return out;
}

/** Repeats the steady middle of a sound, cross-fading the joins. */
function hold(audio, rate, secs = 0.6) {
  const loud = (x) => Math.abs(x) > 0.02;
  const body = audio.slice(audio.findIndex(loud), audio.findLastIndex(loud));
  const mid = body.slice(body.length * 0.2, body.length * 0.7);
  const fade = mid.length >> 2;
  if (fade < 1) throw new Error("nothing to hold: the sound is silent");
  const out = new Float32Array(Math.round(rate * secs));
  for (let at = 0; at < out.length; at += mid.length - fade) {
    for (let i = 0; i < mid.length && at + i < out.length; i++) {
      const up = at === 0 ? 1 : Math.min(1, i / fade);
      const down = Math.min(1, (mid.length - i) / fade);
      out[at + i] += mid[i] * up * down;
    }
  }
  const tail = rate * 0.08;
  for (let i = 0; i < tail; i++) out[out.length - 1 - i] *= i / tail;
  return out;
}

/** Reads the 16-bit mono WAV that espeak-ng returns. */
function wav(bytes) {
  const v = new DataView(Uint8Array.from(bytes).buffer);
  const pcm = new Float32Array((v.byteLength - 44) >> 1);
  for (let i = 0; i < pcm.length; i++) pcm[i] = v.getInt16(44 + i * 2, true) / 32768;
  return { audio: pcm, sampling_rate: v.getUint32(24, true) };
}

// Little words as they sound inside a sentence, not as a list would say them.
const WHOLE = { the: "ðə", a: "ə", is: "ˈɪz", he: "hˈi", i: "ˈI", has: "hˈæz" };

const onlySounds = process.argv.includes("--sounds");
const onlyStories = process.argv.includes("--stories");
// For a new prompt: npm run generate -- --prompts=hello,colour
const onlyPrompts = process.argv.find((a) => a.startsWith("--prompts="))?.slice(10).split(",");
const tts = onlySounds
  ? null
  : await KokoroTTS.from_pretrained("onnx-community/Kokoro-82M-v1.0-ONNX", {
      dtype: "fp32",
      device: "cpu",
    });
const report = {};
function save(name, audio, rate) {
  if (!isRecorded(name)) report[name] = write(name, audio, rate);
}
const ids = (ipa) => tts.tokenizer(ipa, { truncation: true }).input_ids;
const LEAD_IN = "lˈɪsən kˈɛɹfəli. ";

async function sayWord(w) {
  const text = `Listen carefully. ${w[0].toUpperCase()}${w.slice(1)}.`;
  const options = { voice: VOICE, speed: 0.8 };
  const a = WHOLE[w]
    ? await tts.generate_from_ids(ids(`${LEAD_IN}${WHOLE[w]}.`), options)
    : await tts.generate(text, options);
  save(`word_${w}`, lastPhrase(a.audio, a.sampling_rate), a.sampling_rate);
}
if (!onlySounds && !onlyPrompts) {
  for (const w of storyWords) await sayWord(w);
  for (const { id, title, pages } of stories) {
    for (const [i, text] of [title, ...pages].entries()) {
      const a = await tts.generate(text, { voice: VOICE, speed: 0.75 });
      save(i ? `page_${id}_${i}` : `title_${id}`, a.audio, a.sampling_rate);
    }
  }
}
if (!onlySounds && !onlyPrompts && !onlyStories) {
  for (const [c, ipa] of Object.entries(NAMES)) {
    const a = await tts.generate_from_ids(ids(`${LEAD_IN}${ipa}.`), { voice: VOICE, speed: 0.8 });
    save(`name_${c}`, lastPhrase(a.audio, a.sampling_rate), a.sampling_rate);
  }
  for (const w of new Set([...keywords, ...words])) await sayWord(w);
}
if (!onlySounds && !onlyStories) {
  for (const [n, text] of Object.entries(PROMPTS)) {
    if (onlyPrompts && !onlyPrompts.includes(n)) continue;
    const a = await tts.generate(text, { voice: VOICE, speed: 0.9 });
    save(`say_${n}`, a.audio, a.sampling_rate);
  }
}
if (onlyPrompts) {
  console.log(JSON.stringify(report));
  process.exit();
}
const exact = async (name, code, shape = (audio) => audio) => {
  const a = wav(await text2wav(`[[${code}]]`, { voice: "en-us+f2", speed: 90 }));
  save(name, shape(a.audio, a.sampling_rate), a.sampling_rate);
};
// Alone, these come out silent or clipped. Voiced stops cannot be said without a
// trace of vowel, so they get the shortest one; the others are looped to length.
const ALONE = { b: "b@", d: "d@", g: "g@", j: "dZ@", l: "l::", n: "n::", r: "3:" };
const SHAPE = {
  b: (a, rate) => clip(a, rate, 0.15),
  d: (a, rate) => clip(a, rate, 0.15),
  g: (a, rate) => clip(a, rate, 0.15),
  j: (a, rate) => clip(a, rate, 0.22),
  l: hold,
  n: hold,
  r: hold,
};
if (!onlyStories) {
  for (const [c, code] of Object.entries({ ...SOUNDS, ...ALONE })) {
    await exact(`sound_${c}`, code, SHAPE[c]);
  }
  for (const w of words) await exact(`slow_${w}`, stretch(w));
}
for (const w of storyWords.filter((w) => !whole.includes(w))) await exact(`slow_${w}`, stretch(w));
console.log(JSON.stringify(report));
