// A small page for recording the app's voice, one clip at a time.
//
//   cd scripts/voice && npm install && npm run record
//
// Each clip you keep goes straight into the app, and the untouched recording is
// kept in recordings/. Only this computer can reach the page.
import { createReadStream, readFileSync } from "node:fs";
import { createServer } from "node:http";
import { PROMPTS, isRecorded, keywords, save, saveMaster, stories, storyWords, whole, words } from "./clips.mjs";

const HOLD = "Hold it for about a second.";
const SHORT = "Very short. No “uh” after it.";
const SOUNDS = {
  a: ["as in apple", HOLD],
  b: ["as in bear", "Very short. Let go before it turns into “buh”."],
  c: ["as in cat", SHORT],
  d: ["as in dog", "Very short. Let go before it turns into “duh”."],
  e: ["as in egg", HOLD],
  f: ["as in fish", HOLD],
  g: ["as in goat", "Very short. Let go before it turns into “guh”."],
  h: ["as in hat", "Just breath, no voice."],
  i: ["as in igloo", HOLD],
  j: ["as in jam", "Very short. Let go before it turns into “juh”."],
  k: ["as in key", SHORT],
  l: ["as in lion", HOLD],
  m: ["as in moon", `Lips closed. ${HOLD}`],
  n: ["as in nose", HOLD],
  o: ["as in octopus", HOLD],
  p: ["as in pig", "Just a puff of air. No “uh” after it."],
  q: ["as in queen", "“kw”, short."],
  r: ["as in rabbit", `“rrr”, not “er” or “ruh”. ${HOLD}`],
  s: ["as in sun", HOLD],
  t: ["as in tiger", "Just a tap of air. No “uh” after it."],
  u: ["as in umbrella", HOLD],
  v: ["as in violin", HOLD],
  w: ["as in web", "Round lips, short. Not “wuh”."],
  x: ["as at the end of fox", "“ks”, short."],
  y: ["as in yarn", "Short. Not “yuh”."],
  z: ["as in zebra", HOLD],
};
// Prompts that run straight into another clip, such as "Find" and then "m".
const LEADS_ON = new Set(["find", "find_sound", "draw", "starts_with", "spell", "this_is", "it_says"]);

const CLIPS = [
  ...Object.entries(PROMPTS).map(([n, text]) => [
    "Instructions", `say_${n}`, text,
    LEADS_ON.has(n) ? "A letter or word follows this, so keep your voice up at the end." : "Warm and unhurried.",
  ]),
  ...[...new Set([...keywords, ...words])].map((w) => ["Words", `word_${w}`, w, "Clear and natural, a little slow."]),
  ...words.map((w) => [
    "Stretched words", `slow_${w}`, [...w].join(" … "),
    `Say “${w}” in slow motion, sound by sound, without stopping between sounds if you can.`,
  ]),
  ...stories.flatMap(({ id, title, pages }) => [
    ["Stories", `title_${id}`, title, "The name of the story."],
    ...pages.map((text, i) => ["Stories", `page_${id}_${i + 1}`, text, "Read it to a child: slow and full of fun."]),
  ]),
  ...storyWords.map((w) => [
    "Story words", `word_${w}`, w,
    w === "a" ? "As in “a cat”, not the letter’s name." : w === "the" ? "As in “the cat”." : "Clear and natural, a little slow.",
  ]),
  ...storyWords.filter((w) => !whole.includes(w)).map((w) => [
    "Stretched story words", `slow_${w}`, [...w].join(" … "),
    `Say “${w}” in slow motion, sound by sound, without stopping between sounds if you can.`,
  ]),
  ...Object.keys(SOUNDS).map((c) => ["Letter names", `name_${c}`, c.toUpperCase(), "The letter’s name, as in the alphabet song."]),
  ...Object.entries(SOUNDS).map(([c, [like, how]]) => ["Letter sounds", `sound_${c}`, c, `The sound, ${like}. ${how}`]),
].map(([group, name, text, hint]) => ({ group, name, text, hint }));
const known = new Set(CLIPS.map((c) => c.name));

const MAX_BYTES = 48000 * 4 * 30;
const server = createServer(async (req, res) => {
  const reply = (code, type, body) => res.writeHead(code, { "content-type": type, "cache-control": "no-store" }).end(body);
  const name = req.url.split("?")[0].split("/")[2];
  if (req.url === "/") return reply(200, "text/html; charset=utf-8", readFileSync(new URL("record.html", import.meta.url)));
  if (req.url === "/clips")
    return reply(200, "application/json", JSON.stringify(CLIPS.map((c) => ({ ...c, done: isRecorded(c.name) }))));
  if (!known.has(name)) return reply(404, "text/plain", "Not found");
  if (req.method === "GET") {
    const file = createReadStream(new URL(`../../crates/lit-app/assets/voice/${name}.mp3`, import.meta.url));
    file.on("error", () => reply(404, "text/plain", "Not found"));
    file.once("open", () => file.pipe(res.writeHead(200, { "content-type": "audio/mpeg", "cache-control": "no-store" })));
    return;
  }
  // The custom header means other websites cannot send recordings here.
  const rate = Number(req.headers["x-rate"]);
  if (req.method !== "POST" || ![44100, 48000].includes(rate)) return reply(400, "text/plain", "Unsupported recording");
  const parts = [];
  let size = 0;
  for await (const part of req) {
    size += part.length;
    if (size > MAX_BYTES) return reply(413, "text/plain", "That recording is too long.");
    parts.push(part);
  }
  try {
    const audio = new Float32Array(Uint8Array.from(Buffer.concat(parts)).buffer);
    const secs = save(name, audio, rate);
    saveMaster(name, audio, rate);
    reply(200, "application/json", JSON.stringify({ secs }));
  } catch (e) {
    reply(422, "text/plain", e.message);
  }
});
const port = Number(process.env.PORT ?? 8123);
server.listen(port, "127.0.0.1", () => console.log(`Open http://localhost:${port} to record. Ctrl+C to stop.`));
