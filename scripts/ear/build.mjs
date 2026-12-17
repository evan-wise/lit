// Makes the small speech model that lets Wiz recognize letter names on the
// device, in crates/lit-app/assets/ear. Too big for git, so it is made here from
// two pinned downloads (43 MB). Does nothing if it is already up to date.
//
//   node scripts/ear/build.mjs
//
// The engine is Vosk (Kaldi) built for the web, and the model is Vosk's small US
// English one; both Apache 2.0. The model comes with a 46 MB graph of 150,000
// words. We keep only the few we need, which makes it half the size, quicker, and
// much better at telling letters apart.
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { smallGraph, symbols } from "./graph.mjs";

const MODEL = {
  url: "https://alphacephei.com/vosk/models/vosk-model-small-en-us-0.15.zip",
  sha256: "30f26242c4eb449f948e42cb302dd7a686cb29a3423a8367f99ff41780942498",
};
const ENGINE = {
  url: "https://registry.npmjs.org/@lichess-org/vosk-browser/-/vosk-browser-0.0.3.tgz",
  sha256: "4ffa35538ce5f0ab1d9ddad12553405f475e97c1fe734f8b4a5cfad2fec58fa4",
};

// What Wiz can tell apart. A letter counts only if it fits better than all the
// others and than everything in OTHER, so words children are likely to say
// instead belong there. `zed` is the British name for z.
const LETTERS = [..."abcdefghijklmnopqrstuvwxyz", "zed"];
const rust = (f) =>
  readFileSync(new URL(`../../crates/lit-core/src/${f}`, import.meta.url), "utf8");
const pictures = [...rust("letters.rs").matchAll(/ l\('.', "(\w+)"/g)].map((m) => m[1]);
const words = [...rust("words.rs").matchAll(/ w\("(\w+)"/g)].map((m) => m[1]);
const OTHER = [
  ...pictures,
  ...words,
  ..."one two three four five six seven eight nine ten".split(" "),
  ..."yes no um uh what okay mommy daddy don't know that this the it's is".split(" "),
  // Letter sounds, as near as the model's dictionary gets.
  ..."buh duh puh kuh ah mmm ss zz fff sh".split(" "),
  "[unk]",
];

const out = fileURLToPath(new URL("../../crates/lit-app/assets/ear/", import.meta.url));
const here = (f) => readFileSync(new URL(f, import.meta.url));
const stamp = createHash("sha256")
  .update(here("build.mjs"))
  .update(here("graph.mjs"))
  .update(here("worker.js"))
  .update([...LETTERS, ...OTHER].join())
  .digest("hex");
const files = ["model.bin", "vosk.wasm", "worker.js", "version"];
if (files.every((f) => existsSync(out + f)) && readFileSync(out + "version", "utf8") === stamp) {
  process.exit();
}

async function download({ url, sha256 }) {
  console.log(`Downloading ${url}`);
  const reply = await fetch(url);
  if (!reply.ok) throw new Error(`${url}: ${reply.status}`);
  const bytes = Buffer.from(await reply.arrayBuffer());
  const got = createHash("sha256").update(bytes).digest("hex");
  if (got !== sha256) throw new Error(`${url} has changed: expected ${sha256}, got ${got}`);
  return bytes;
}

const tmp = mkdtempSync(join(tmpdir(), "lit-ear-"));
try {
  const run = (cmd, ...args) => execFileSync(cmd, args, { cwd: tmp });
  const [model, engine] = await Promise.all([download(MODEL), download(ENGINE)]);
  writeFileSync(join(tmp, "model.zip"), model);
  writeFileSync(join(tmp, "engine.tgz"), engine);
  run("unzip", "-q", "model.zip");
  run("tar", "xzf", "engine.tgz");

  const dir = join(tmp, "vosk-model-small-en-us-0.15");
  const names = symbols(readFileSync(join(dir, "graph/Gr.fst")));
  const wanted = [...new Set([...LETTERS, ...OTHER])];
  const ids = wanted.map((w) => names.get(w) ?? fail(`the model does not know "${w}"`));
  const silent = readFileSync(join(dir, "graph/disambig_tid.int"), "utf8").trim().split("\n");
  const graph = smallGraph(readFileSync(join(dir, "graph/HCLr.fst")), ids, silent.map(Number));
  for (const f of ["Gr.fst", "HCLr.fst", "disambig_tid.int"]) rmSync(join(dir, "graph", f));
  writeFileSync(join(dir, "graph/HCLG.fst"), graph);
  const table = ["<eps> 0", ...wanted.map((w, i) => `${w} ${ids[i]}`)];
  writeFileSync(join(dir, "graph/words.txt"), `${table.join("\n")}\n`);

  // The package's own worker keeps a copy in IndexedDB and goes through several
  // messages per answer. Ours does neither, so take only the engine's loader.
  const [loader, rest] = readFileSync(join(tmp, "package/dist/vosk.worker.js"), "utf8").split(
    "// src/vosk.interfaces.ts",
  );
  if (!rest) fail("the engine's worker is not laid out as expected");

  mkdirSync(out, { recursive: true });
  // Named .bin because Android's build may unpack files it knows are compressed.
  const tar = ["--sort=name", "--mtime=2020-01-01", "--owner=0", "--group=0", "--numeric-owner"];
  run("tar", ...tar, "-czf", `${out}model.bin`, "vosk-model-small-en-us-0.15");
  writeFileSync(`${out}vosk.wasm`, readFileSync(join(tmp, "package/dist/vosk.wasm")));
  writeFileSync(`${out}worker.js`, loader + here("worker.js"));
  writeFileSync(`${out}version`, stamp);
  console.log(`Made ${out}`);
} finally {
  rmSync(tmp, { recursive: true, force: true });
}

function fail(why) {
  throw new Error(why);
}
