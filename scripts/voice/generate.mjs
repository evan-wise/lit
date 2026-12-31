// Makes the built-in voice, Teacher, into crates/lit-app/assets/voice.
//
//   cd scripts/voice && npm install && npm run generate -- --missing
//
// Needs Node, uv, ffmpeg and, the first time, a download of about 15 GB. All of it
// runs on this computer. Without --missing it makes every clip again, in about half
// an hour. `--only=sound_t,word_cat` makes just those.
//
// Three models, each for what it does well:
//  - Qwen3-TTS says sentences and words with feeling (`say.py`).
//  - Kokoro says single sounds, slow words and letter names, as it can be told exactly
//    which sounds to make and says when each begins (`sounds.py`).
//  - Chatterbox gives Kokoro's Teacher's voice (`convert.py`).
//
// Clips recorded in the app and fetched with pull.mjs are never overwritten.
import { execFileSync } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { clips, isRecorded, OUT, readWav, save } from "./clips.mjs";

const HERE = fileURLToPath(new URL(".", import.meta.url));
const WORK = fileURLToPath(new URL("../../target/voice/", import.meta.url));
const TRIES = 4;
const LEAD = "Listen carefully.";

// Little words as they sound inside a sentence, not as a list would say them.
const WHOLE = {
  the: "ðə",
  is: "ˈɪz",
  he: "hˈi",
  i: "ˈI",
  has: "hˈæz",
  to: "tˈu",
  was: "wˈʌz",
  you: "jˈu",
};

const folder = (name) => {
  const path = join(WORK, name);
  rmSync(path, { recursive: true, force: true });
  mkdirSync(path, { recursive: true });
  return path;
};
const run = (script, ...args) =>
  execFileSync("uv", ["run", "--script", join(HERE, script), ...args], {
    stdio: "inherit",
  });
const jobsFile = (name, jobs) => {
  const path = join(WORK, name);
  writeFileSync(path, JSON.stringify(Object.fromEntries(jobs)));
  return path;
};
const wav = (path) =>
  readWav(
    execFileSync(
      "ffmpeg",
      ["-v", "error", "-i", path, "-ac", "1", "-c:a", "pcm_s16le"].concat(
        // Without the notes some encoders add, which would move the sound along.
        ["-fflags", "+bitexact", "-map_metadata", "-1", "-f", "wav", "-"],
      ),
      { maxBuffer: 1e9 },
    ),
  );

// Said the same, but spelled another way by the listener.
const SAME = {
  whiz: "wiz",
  wizz: "wiz",
  son: "sun",
  read: "red",
  jett: "jet",
  bare: "bear",
  knot: "not",
  cannot: "can not",
  aunt: "ant",
  matt: "mat",
};

/** Only the words, as they sound. */
const words = (text) =>
  text
    .toLowerCase()
    .replace(/[^a-z ]/g, "")
    .split(/\s+/)
    .filter(Boolean)
    .map((word) => SAME[word] ?? word)
    .join(" ");

const only = process.argv
  .find((a) => a.startsWith("--only="))
  ?.slice(7)
  .split(",");
const missing = process.argv.includes("--missing");
const wanted = clips.filter(
  ({ name }) =>
    !isRecorded(name) &&
    (!only || only.includes(name)) &&
    !(missing && existsSync(new URL(`${name}.mp3`, OUT))),
);
mkdirSync(WORK, { recursive: true });

const exact = [];
let toSay = [];
for (const { name, text } of wanted) {
  const [kind, which] = name.split("_");
  // On its own, "a" is the sound of "u", which can be held long enough to hear.
  if (name === "word_a") exact.push([name, ["sound", "u"]]);
  else if (kind === "word" && WHOLE[which])
    exact.push([name, ["ipa", WHOLE[which]]]);
  else if (kind === "word")
    toSay.push([name, `${text[0].toUpperCase()}${text.slice(1)}.`]);
  else if (kind === "slow") exact.push([name, [kind, text]]);
  else if (kind === "sound" || kind === "name")
    exact.push([name, [kind, which]]);
  else toSay.push([name, text]);
}

for (let round = 1; toSay.length && round <= TRIES; round++) {
  const said = folder("said");
  run(
    "say.py",
    jobsFile("say.json", [["lead", LEAD], ...toSay]),
    said,
    String(round),
  );
  run("convert.py", "hear", said);
  const heard = JSON.parse(readFileSync(join(said, "heard.json"), "utf8"));
  toSay = toSay.filter(([name, text]) => {
    const word = name.startsWith("word_");
    const { audio, sampling_rate } = wav(join(said, `${name}.wav`));
    const right = word ? `${LEAD} ${name.slice(5)}` : text;
    const seconds = audio.length / sampling_rate;
    if (words(heard[name]) === words(right) && seconds < (word ? 2 : 15)) {
      save(name, audio, sampling_rate);
      return false;
    }
    console.log(`${name}: heard “${heard[name]}”`);
    return true;
  });
  console.log(`Round ${round}: ${toSay.length} to say again`);
}
// A word that is never understood is said sound by sound instead. A sentence is not.
for (const [name] of toSay)
  if (name.startsWith("word_")) exact.push([name, ["word", name.slice(5)]]);
  else console.log(`NOT MADE: ${name}. Try again, or change its words.`);

if (exact.length) {
  const [plain, voiced, cut] = ["plain", "voiced", "cut"].map(folder);
  run("sounds.py", "speak", jobsFile("exact.json", exact), plain);
  run("convert.py", "voice", plain, voiced);
  run("sounds.py", "cut", plain, voiced, cut);
  for (const [name] of exact) {
    const { audio, sampling_rate } = wav(join(cut, `${name}.wav`));
    save(name, audio, sampling_rate);
  }
}
console.log(`Made ${wanted.length} clips.`);
