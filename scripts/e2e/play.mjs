// Plays the built web app in a real browser, the way a child would.
//
//   (cd crates/lit-app && dx build --platform web --release)
//   cd scripts/e2e && npm install && npx playwright install chromium && npm test
//
// Set SHOTS to a folder to save a screenshot of each kind of exercise.
import assert from "node:assert/strict";
import { createReadStream, existsSync, statSync } from "node:fs";
import { createServer } from "node:http";
import { extname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const ROOT = fileURLToPath(new URL("../../target/dx/lit-app/release/web/public", import.meta.url));
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".mp3": "audio/mpeg" };
const server = createServer((req, res) => {
  const path = join(ROOT, new URL(req.url, "http://x").pathname.replace(/\/$/, "/index.html"));
  if (!path.startsWith(ROOT) || !existsSync(path) || !statSync(path).isFile()) return res.writeHead(404).end();
  res.writeHead(200, { "content-type": TYPES[extname(path)] ?? "application/octet-stream" });
  createReadStream(path).pipe(res);
}).listen(0);
const url = `http://localhost:${server.address().port}/`;

const strokes = Object.fromEntries(
  (await import("node:fs")).readFileSync(new URL("../../crates/lit-core/src/letter-strokes.txt", import.meta.url), "utf8")
    .trim().split("\n").map((l) => [l[0], l.slice(1).split("|").map((s) => s.trim())]),
);

const WIDE = { width: 1024, height: 768 };
const TALL = { width: 390, height: 844 };
// The pretend microphone beeps, which counts as a voice.
const browser = await chromium.launch({ args: ["--use-fake-device-for-media-stream", "--use-fake-ui-for-media-stream"] });
const page = await browser.newPage({ viewport: WIDE, permissions: ["microphone"] });
const problems = [];
const clips = new Set();
page.on("pageerror", (e) => problems.push(`page error: ${e.message}`));
page.on("console", (m) => m.type() === "error" && problems.push(`console: ${m.text()}`));
page.on("response", (r) => {
  if (r.status() >= 400 && !r.url().endsWith("favicon.ico")) problems.push(`${r.status()} ${r.url()}`);
  if (r.url().endsWith(".mp3")) clips.add(r.url().split("/").pop());
});

const button = (name) => page.getByRole("button", { name, exact: true });
const saved = () => page.evaluate(() => JSON.parse(localStorage.getItem("lit-progress") ?? "null"));
/** Saves the screen both ways round, once anything moving has settled. */
const taken = new Set();
async function shot(name) {
  if (!process.env.SHOTS || taken.has(name)) return;
  taken.add(name);
  for (const [way, size] of [["tall", TALL], ["wide", WIDE]]) {
    await page.setViewportSize(size);
    await page.waitForTimeout(way === "tall" ? 900 : 300);
    await page.screenshot({ path: join(process.env.SHOTS, `${name}-${way}.png`) });
  }
}

async function draw(letter) {
  const box = await page.locator("#draw").boundingBox();
  for (const d of strokes[letter]) {
    const points = await page.evaluate((d) => {
      const p = document.createElementNS("http://www.w3.org/2000/svg", "path");
      p.setAttribute("d", d);
      return Array.from({ length: 25 }, (_, i) => p.getPointAtLength((p.getTotalLength() * i) / 24)).map((q) => [q.x, q.y]);
    }, d);
    const at = ([x, y]) => [box.x + 60 + x * 1.6, box.y + 40 + y * 1.6];
    await page.mouse.move(...at(points[0]));
    await page.mouse.down();
    for (const p of points) await page.mouse.move(...at(p));
    await page.mouse.up();
  }
}

/**
 * Draws a letter by touch as a small child might: in a corner, small, squashed,
 * leaning and shaky, with the other hand touching the screen half way.
 */
async function drawWonky(letter) {
  const box = await page.locator("#draw").boundingBox();
  const cdp = await page.context().newCDPSession(page);
  const touch = (type, ...points) =>
    cdp.send("Input.dispatchTouchEvent", { type, touchPoints: points.map(([x, y], id) => ({ x, y, id })) });
  const hand = [box.x + box.width - 25, box.y + box.height - 25];
  for (const d of strokes[letter]) {
    const points = await page.evaluate((d) => {
      const p = document.createElementNS("http://www.w3.org/2000/svg", "path");
      p.setAttribute("d", d);
      return Array.from({ length: 25 }, (_, i) => p.getPointAtLength((p.getTotalLength() * i) / 24)).map((q) => [q.x, q.y]);
    }, d);
    const at = ([x, y], i) => [
      box.x + 12 + (x + (140 - y) * 0.15) * 0.95 + 4 * Math.sin(i / 3),
      box.y + 10 + y * 0.7 + 3 * Math.cos(i / 4),
    ];
    const line = points.map(at);
    await touch("touchStart", line[0]);
    for (const [i, p] of line.entries()) {
      if (i > 8 && i < 14) await touch(i === 9 ? "touchStart" : "touchMove", p, [hand[0], hand[1] + i / 4]);
      else if (i === 14) await touch("touchEnd", p);
      else await touch("touchMove", p);
    }
    await touch("touchEnd");
  }
  await cdp.detach();
}

/** Whether the letter to trace was showing, for each drawing question. */
const guides = new Set();
const SPOKEN = ["NameLetter", "SaySound", "SayWord"];
/** Does one exercise. `how` is "right", "helped" or "missed". */
async function answer(how, pen = draw) {
  const play = page.locator("[data-kind]");
  const kind = await play.getAttribute("data-kind");
  const target = await play.getAttribute("data-target");
  const intro = (await play.locator("[data-choice], #draw").count()) === 0 && (await button("Next").count()) === 1;
  if (intro) {
    await shot("Introduce");
    await button("Next").click();
  }
  await shot(kind);
  const wrong = () => play.locator(`[data-choice]:not([disabled]):not([data-choice="${target}"])`);
  const slips = { right: 0, helped: 1, missed: 2 }[how];
  if (SPOKEN.includes(kind)) {
    if (how === "helped") await button(kind === "SayWord" ? "Hear the sounds" : "Hear the answer").click();
    await button(how === "missed" ? "Not yet" : "Yes").click();
  } else if (kind === "DrawLetter") {
    guides.add(await play.locator("#draw .guide").count());
    for (let i = 0; i < slips; i++) {
      await draw(target === "l" ? "o" : "l");
      await button("Done").click();
    }
    if (how === "helped") await shot("DrawLetter-helped");
    if (how !== "missed") {
      await pen(target);
      if (pen === drawWonky) {
        await shot("DrawLetter-wonky");
        await page.setViewportSize(TALL);
      }
      await button("Done").click();
    }
  } else if (kind === "SpellWord") {
    const spare = play.locator("[data-choice]").filter({ hasNot: page.locator("x") });
    const all = await spare.evaluateAll((els) => els.map((e) => e.dataset.choice));
    const bad = all.find((c) => !target.includes(c));
    for (let i = 0; i < slips; i++) await play.locator(`[data-choice="${bad}"]`).click();
    if (how !== "missed") for (const c of target) await play.locator(`[data-choice="${c}"]`).click();
  } else {
    for (let i = 0; i < slips; i++) await wrong().first().click();
    if (how !== "missed") await play.locator(`[data-choice="${target}"]`).click();
  }
  await button("Next").waitFor();
  await shot(`Feedback-${how}`);
  const before = (await saved())?.history.length ?? 0;
  await button("Next").click();
  await page.waitForFunction((n) => JSON.parse(localStorage.getItem("lit-progress")).history.length > n, before);
  const last = (await saved()).history.at(-1);
  assert.deepEqual(last.skill, { kind, target });
  assert.equal(last.outcome, { right: "Unaided", helped: "Helped", missed: "Missed" }[how], `${kind} ${target}`);
  return kind;
}

async function sitting(hows) {
  const kinds = [];
  await button("Play").click();
  for (let i = 0; i < 10; i++) kinds.push(await answer(hows[i % hows.length]));
  return kinds;
}

const PIN = "2580";
async function type(pin) {
  for (const digit of pin) await button(digit).click();
}
/** Opens one of the books on the grown-ups' page. */
async function open(title) {
  const book = page.locator("details", { has: page.getByRole("img", { name: title, exact: true }) });
  if (!(await book.evaluate((b) => b.open))) await book.locator("summary").click();
  await shot(`GrownUps-${title.split(" ")[0]}`);
}
async function grownUps(...clicks) {
  await button("Grown-ups").click();
  await shot("Gate");
  await type(PIN);
  for (const c of clicks) await c();
  await button("Home").click();
}
const skipBreak = async () => {
  await open("Time limits");
  await button("Start a sitting now").click();
};
const erase = async () => {
  await open("Time limits");
  await button("Erase all progress").click();
  await page.getByText("Yes, erase everything").click();
};
const startAt = async (stage) => {
  await open("Progress");
  await button("Start here").nth(stage).click();
};
const family = () => page.evaluate(() => JSON.parse(localStorage.getItem("lit-family")));

await page.goto(url);
// A grown-up sets things up first. Nothing is kept until they reach the end.
await shot("Setup-household");
await button("Mom and Dad").click();
await button("Back").click();
await button("Two moms").click();
await button("Grown-up 2").click();
await button("Headscarf").click();
await button("Skin 6").click();
await shot("Setup-grown-ups");
await button("Next").click();
await shot("Setup-pin");
await type(PIN);
await type("1111");
await page.getByText("Those two were different").waitFor();
await type(PIN);
await type(PIN);
assert.equal(await button("Next").count(), 0, "a name is needed");
await page.getByLabel("First name").fill("  Zara ");
await shot("Setup-name");
await button("Next").click();
assert.equal(await button("Beard").count(), 0, "not for children");
await button("Bunches").click();
await shot("Setup-child");
assert.equal(await family(), null);
await button("Next").click();
// First of all, a favourite colour. Wiz takes it, and it is remembered.
await button("blue").waitFor();
assert.equal(await button("Done").count(), 0, "a colour must be chosen first");
await shot("Colours-first");
await button("blue").click();
await shot("Colours");
await button("Done").click();
await button("Play").waitFor();
await page.reload();
await button("Choose a colour").click();
assert.equal(await button("blue").getAttribute("aria-pressed"), "true");
await button("pink").click();
await button("Done").click();
const favourite = () => page.locator(".app").evaluate((e) => e.style.getPropertyValue("--p0"));
assert.match(await favourite(), /^#ff7[ab]b[789]$/);
await shot("Home");
{
  const f = await family();
  assert.deepEqual([f.name, f.pin, f.child.hair], ["Zara", PIN, "Bunches"]);
  assert.deepEqual(f.grown_ups.map((g) => [g.role, g.look.hair]), [["Mom", "Long"], ["Mom", "Headscarf"]]);
}

// The grown-ups' page stays shut without the PIN, which a sum can replace.
await button("Grown-ups").click();
await type("0000");
await page.getByText("That's not it").waitFor();
await page.keyboard.type("12");
await page.keyboard.press("Backspace");
await page.keyboard.type("580"); // 1580
await page.waitForTimeout(100);
assert.equal(await page.locator("details").count(), 0);
await button("Forgot your PIN?").click();
await shot("Gate-forgotten");
const [a, b] = (await page.getByRole("img", { name: /^What is/ }).getAttribute("aria-label")).match(/\d+/g);
await page.keyboard.type(String(a * b));
for (const pin of ["1470", "1470"]) await type(pin);
await button("Home").click();
assert.equal((await family()).pin, "1470");
await button("Grown-ups").click();
await page.keyboard.type("1470");
await open("Your family");
await button("Change the PIN").click();
await type(PIN);
await type(PIN);
// Changing the family, or thinking better of it.
await open("Your family");
await button("Change Zara's name or picture").click();
await button("Back").click();
await open("Your family");
await button("Change Zara's name or picture").click();
await page.getByLabel("First name").fill("Émile");
await button("Next").click();
await button("Next").click();
await open("Your family");
assert.equal((await saved()).initial, null, "Lit does not teach É");
await button("Change Émile's name or picture").click();
await page.getByLabel("First name").fill("Zara");
await page.keyboard.press("Enter");
await button("Next").click();
await button("Home").click();
assert.equal((await saved()).initial, "z");

// A whole first day.
const seen = new Set(await sitting(["right", "helped", "right", "missed"]));
assert.equal((await saved()).history[0].skill.target, "z", "their own letter comes first");
await page.getByText("Resting").waitFor();
await shot("Resting");
await page.reload();
await page.getByText("Resting").waitFor(); // Closing the app does not cut the break short.
for (let i = 0; i < 2; i++) {
  await grownUps(skipBreak);
  (await sitting(["right"])).forEach((k) => seen.add(k));
}
await page.getByText("All done for today").waitFor();
await shot("DoneForToday");
await grownUps(skipBreak); // A grown-up may allow one more, for testing.
await button("Play").waitFor();

// Then start further along, until every kind of exercise has been right, helped and missed.
const left = new Map();
const KINDS = "FindLetter NameLetter DrawLetter FindSound SaySound FirstSound BlendWord ReadWord SayWord SpellWord".split(" ");
for (const k of KINDS) left.set(k, ["missed", "helped", "right"]);
for (const stage of [0, 1, 2, 3]) {
  await grownUps(
    erase,
    () => startAt(stage),
  );
  for (let day = 0; day < 3; day++) {
    if (day) await grownUps(skipBreak);
    await button("Play").click();
    for (let i = 0; i < 10; i++) {
      const kind = await page.locator("[data-kind]").getAttribute("data-kind");
      seen.add(await answer(left.get(kind).pop() ?? "right"));
    }
  }
}

// Wonky letters in the corner of a phone count first time.
await page.setViewportSize(TALL);
await grownUps(erase, () => startAt(0));
for (let drawn = 0, day = 0; drawn < 5; day++) {
  assert.ok(day < 10, "too few letters to draw");
  if (day) await grownUps(skipBreak);
  await button("Play").click();
  for (let i = 0; i < 10; i++) if ((await answer("right", drawWonky)) === "DrawLetter") drawn++;
}
await page.setViewportSize(WIDE);

// Letters learned a while ago come back, to be drawn from memory.
await grownUps(erase, () => startAt(1));
await page.evaluate(() => {
  const p = JSON.parse(localStorage.getItem("lit-progress"));
  for (const [skill, card] of p.cards) if (skill.kind === "DrawLetter") card.last_day -= 30;
  localStorage.setItem("lit-progress", JSON.stringify(p));
});
await page.reload();
await button("Play").click();
for (let i = 0; (await answer("right")) !== "DrawLetter"; i++) assert.ok(i < 9, "no letter to draw from memory");

// Wiz listens. Whatever he hears, no answer is ever marked wrong.
async function spoken(expected, recogniser, choice = "Wiz listens, with", word = false) {
  await page.evaluate((r) => {
    localStorage.removeItem("lit-progress");
    r ? localStorage.setItem("lit-recogniser", r) : localStorage.removeItem("lit-recogniser");
  }, recogniser);
  await page.reload();
  await grownUps(
    () => startAt(word ? 3 : expected === "Unaided" ? 0 : 1),
    () => open("Saying it aloud"),
    () => page.getByLabel(choice).check(),
    () => page.getByText(/^(Ready|The microphone)/).waitFor({ timeout: 60000 }),
  );
  await button("Play").click();
  for (let i = 0; i < 30; i++) {
    if (await button("Choose a colour").count()) {
      await grownUps(skipBreak);
      await button("Play").click();
    }
    await page.locator("[data-kind]").waitFor();
    const kind = await page.locator("[data-kind]").getAttribute("data-kind");
    const wanted = word ? kind === "SayWord" : expected !== "Unaided" || kind === "NameLetter";
    if (SPOKEN.includes(kind) && !wanted) {
      await button("Talk to Wiz").click(); // Sounds are never matched, only names and words.
      await button("Next").click({ timeout: 12000 });
      continue;
    }
    if (SPOKEN.includes(kind)) {
      await shot(`Listening-${expected}${word ? "-word" : ""}`);
      if (expected === "Missed") {
        await page.evaluate(() => (navigator.mediaDevices.getUserMedia = async () => { throw new Error("blocked"); }));
        await button("Talk to Wiz").click();
        await button("Not yet").click(); // The microphone is blocked, so a grown-up judges.
      } else await button("Talk to Wiz").click();
      if (expected === "Tried") {
        await page.locator(".mic.on").waitFor();
        await shot("Listening-now");
      }
      await button("Next").waitFor({ timeout: 12000 });
      await button("Next").click();
      await page.waitForFunction((o) => JSON.parse(localStorage.getItem("lit-progress")).history.at(-1).outcome === o, expected);
      return;
    }
    await answer("right");
  }
  assert.fail("no spoken question");
}
// This browser crashes if asked about recognition. The app must remember that.
await spoken("Tried", "asking");
await spoken("Missed", "asking");
// A stand-in for a browser that recognises speech on the device.
await page.addInitScript(() => {
  if (!sessionStorage.getItem("recognise")) return;
  window.SpeechRecognition = class {
    static available = async () => "available";
    get processLocally() { return this.local; }
    set processLocally(v) { this.local = v; }
    start() {
      if (!this.local) throw new Error("must stay on the device");
      const target = document.querySelector("[data-target]").dataset.target;
      setTimeout(() => this.onresult({ results: [[{ transcript: `${target.toUpperCase()}.` }]] }), 300);
    }
    abort() {}
  };
});
await page.evaluate(() => sessionStorage.setItem("recognise", "1"));
await spoken("Unaided");
assert.equal(await page.evaluate(() => localStorage.getItem("lit-recogniser")), "yes");

// Wiz's own speech model, with the microphone hearing one of the app's clips.
await page.evaluate(() => sessionStorage.removeItem("recognise"));
await page.addInitScript(() => {
  navigator.mediaDevices.getUserMedia = async () => {
    const voice = performance.getEntriesByType("resource").find((r) => r.name.endsWith(".mp3"));
    const target = document.querySelector("[data-target]")?.dataset.target ?? "a";
    const other = target.length > 1 ? (target === "web" ? "cup" : "web") : target === "o" ? "s" : "o";
    const said = { right: target, wrong: other }[sessionStorage.getItem("say")];
    const ctx = new AudioContext();
    const out = ctx.createMediaStreamDestination();
    if (voice && said) {
      const clip = ctx.createBufferSource();
      const file = await fetch(voice.name.replace(/[^/]+$/, `${said.length > 1 ? "word" : "name"}_${said}.mp3`));
      clip.buffer = await ctx.decodeAudioData(await file.arrayBuffer());
      clip.connect(out);
      clip.start(ctx.currentTime + 0.6);
    }
    return out.stream;
  };
});
const says = (what) => page.evaluate((w) => sessionStorage.setItem("say", w), what);
const OWN = "knows letter names and short words";
await says("right");
await spoken("Unaided", null, OWN);
await says("wrong");
await spoken("Tried", null, OWN);
await spoken("Tried", null, OWN, true);
await says("right");
await spoken("Unaided", null, OWN, true);
// A grown-up can hear for themselves what Wiz makes of a voice. With no question
// on screen, the pretend microphone says "a".
await button("Home").click();
await grownUps(
  () => open("Saying it aloud"),
  () => button("Test Wiz’s listening").click(),
  () => page.getByText(/^Wiz heard “a”, in [\d.]+ seconds\. Getting ready took him/).waitFor({ timeout: 20000 }),
  () => shot("GrownUps-listening-test"),
);
assert.equal(await page.evaluate(() => localStorage.getItem("lit-model")), "yes");

// Stories appear once they can be read, or once a grown-up opens them.
await page.reload();
await grownUps(skipBreak, erase);
assert.equal(await button("Stories").count(), 0);
await grownUps(
  () => open("Stories"),
  () => page.getByLabel("Open every story now").check(),
);
await shot("Home-stories");
await button("Stories").click();
await shot("Shelf");
await button("The Big Red Bus").click();
const heard = (name) => page.waitForResponse((r) => r.url().includes(`/${name}.`), { timeout: 5000 });
await Promise.all([heard("word_bus"), button("bus").click()]);
await Promise.all([heard("page_bus_1"), button("Hear it again").click()]);
await button("Next").click();
await button("Page back").click();
for (let n = 1; n <= 6; n++) {
  await page.locator(`[data-page="${n}"]`).waitFor();
  await shot(`Story-${n}`);
  await button("Next").click();
}
await page.getByRole("img", { name: "The end" }).waitFor();
await button("Next").click();
await page.getByText("Resting").waitFor(); // A story counts as a sitting.
assert.equal(await button("Stories").count(), 0);

// With no connection at all, the app still opens and speaks.
await page.waitForFunction(async () => (await (await caches.open("lit")).keys()).length > 215);
server.close();
server.closeAllConnections();
await page.context().setOffline(true);
await page.reload();
await grownUps(skipBreak, erase);
await button("Play").click();
const offline = await page.evaluate(() => fetch("/assets/voice/word_web.mp3").then((r) => r.ok && r.blob()).then((b) => b.size));
assert.ok(offline > 1000, "clips must be available offline");
await answer("right");
await says("right");
await spoken("Unaided", null, OWN); // Wiz's own model was kept too.

await browser.close();
console.log("kinds seen:", [...seen].join(", "));
const untested = [...left].filter(([, l]) => l.length).map(([k, l]) => `${k}: ${l}`);
console.log("clips played:", clips.size, "| not tested:", untested.join("; ") || "nothing");
assert.deepEqual(KINDS.filter((k) => !seen.has(k)), [], "kinds never reached");
assert.deepEqual([...guides].sort(), [0, 1], "traced at first, then from memory");
assert.deepEqual(problems, []);
console.log("ok");
