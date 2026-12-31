// What a family does with the app, for the tests to share.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test as base, expect } from "@playwright/test";

export { expect };
export const WIDE = { width: 1024, height: 768 };
export const TALL = { width: 390, height: 844 };
export const PIN = "2580";

/** Where "Start here" is found for each stage on the Progress page. */
/** How many voice clips there are. A test in lit-core checks that none is missing. */
export const CLIPS = readdirSync(
  new URL("../crates/lit-app/assets/voice/", import.meta.url),
).length;

const STAGES = {
  letters: 0,
  sounds: 1,
  capitals: 2,
  blending: 3,
  words: 4,
  littleWords: 5,
  teams: 6,
};

/** A word split into sounds, as the spelling tiles are. */
export const sounds = (word) => word.match(/sh|ch|th|ck|./g);

const SPOKEN = ["NameLetter", "SaySound", "SayWord"];
const OUTCOMES = { right: "Unaided", helped: "Helped", missed: "Missed" };

const strokes = Object.fromEntries(
  readFileSync(
    new URL("../crates/lit-core/src/letter-strokes.txt", import.meta.url),
    "utf8",
  )
    .trim()
    .split("\n")
    .map((l) => [
      l[0],
      l
        .slice(1)
        .split("|")
        .map((s) => s.trim()),
    ]),
);

/** `app` fails its test if the page reports any error. It starts with nothing saved. */
export const test = base.extend({
  app: async ({ page }, use) => {
    const problems = watch(page);
    await use(new App(page));
    expect(problems).toEqual([]);
  },
});

function watch(page) {
  const problems = [];
  page.on("pageerror", (e) => problems.push(`page error: ${e.message}`));
  page.on(
    "console",
    (m) => m.type() === "error" && problems.push(`console: ${m.text()}`),
  );
  page.on("response", (r) => {
    if (r.status() >= 400 && !r.url().endsWith("favicon.ico"))
      problems.push(`${r.status()} ${r.url()}`);
  });
  return problems;
}

const look = (hair, hair_colour, clothes, beard = false) => ({
  skin: 2,
  hair,
  hair_colour,
  clothes,
  glasses: false,
  beard,
});
const family = (name) => ({
  children: [{ id: 0, name, look: look("Cropped", 1, 2) }],
  playing: 0,
  next_child: 1,
  grown_ups: [
    { role: "Mom", look: look("Long", 2, 0) },
    { role: "Dad", look: look("Parted", 1, 5, true) },
  ],
  pin: PIN,
});
const progress = (name) => ({
  version: 1,
  listener: "GrownUp",
  all_stories: false,
  calm: false,
  short_sittings: false,
  initial: name[0].toLowerCase(),
  cards: [],
  history: [],
  trial: 0,
  today: { day: 0, sessions: 0, done: 0, rest_until: 0, length: 0 },
  place: 0,
  found: 0,
  outfit: { hat: null, glasses: null },
});

export class App {
  /** Whether the letter to trace was showing, for each drawing question. */
  traced = [];

  constructor(page) {
    this.page = page;
  }

  button(name) {
    return this.page.getByRole("button", { name, exact: true });
  }

  /** Waits until things can be pressed: not while a screen arrives, nor just after
   *  a press. Playwright's own clicks wait by themselves; keys and touches do not. */
  async ready() {
    await this.page.locator("html:not(.hold)").waitFor();
  }

  stored(key) {
    return this.page.evaluate((k) => JSON.parse(localStorage.getItem(k)), key);
  }
  progress() {
    return this.stored("lit-progress");
  }
  family() {
    return this.stored("lit-family");
  }

  /** Changes what is saved for the first child, as `change` does, and reloads. */
  async patchProgress(change, ...args) {
    await this.page.evaluate(
      ([change, args]) => {
        const p = JSON.parse(localStorage.getItem("lit-progress"));
        new Function(`return ${change}`)()(p, ...args);
        localStorage.setItem("lit-progress", JSON.stringify(p));
      },
      [String(change), args],
    );
    await this.page.reload();
  }

  /** Saves the screen both ways round, if SHOTS is set. */
  async shot(name) {
    if (!process.env.SHOTS) return;
    const before = this.page.viewportSize();
    for (const [way, size] of [
      ["tall", TALL],
      ["wide", WIDE],
    ]) {
      await this.page.setViewportSize(size);
      await this.page.waitForTimeout(900); // For anything moving to settle.
      await this.page.screenshot({
        path: join(process.env.SHOTS, `${name}-${way}.png`),
      });
    }
    await this.page.setViewportSize(before);
  }

  /** Opens the app as if these things had been saved before. */
  async startWith(entries) {
    // A page of the same site that does not run the app.
    await this.page.route("**/blank", (r) =>
      r.fulfill({ contentType: "text/html", body: "" }),
    );
    await this.page.goto("blank");
    await this.page.evaluate((entries) => {
      localStorage.clear();
      for (const [k, v] of Object.entries(entries))
        localStorage.setItem(k, typeof v === "string" ? v : JSON.stringify(v));
    }, entries);
    await this.page.goto("./");
  }

  /** Starts on the street, with what `setUpByHand` leaves saved. */
  async setUp(name = "Zara") {
    await this.startWith({
      "lit-family": family(name),
      "lit-progress": progress(name),
      "lit-colour": "#2a6bff",
    });
    await this.button("Play").waitFor();
  }

  /** The quickest way through setup, to the street. */
  async setUpByHand(name = "Zara") {
    await this.page.goto("./");
    await this.button("Mom and Dad").click();
    await this.button("Next").click();
    await this.type(PIN);
    await this.type(PIN);
    await this.page.getByLabel("First name").fill(name);
    await this.button("Next").click();
    await this.button("Next").click();
    await this.button("blue").click();
    await this.button("Done").click();
    await this.button("Play").waitFor();
  }

  async type(pin) {
    for (const digit of pin) await this.button(digit).click();
  }

  /** Goes to the grown-ups' page, does `what`, and comes back to the street. */
  async grownUps(...what) {
    await this.button("Grown-ups").click();
    await this.type(PIN);
    await this.page.getByRole("region").waitFor();
    for (const act of what) await act();
    await this.button("Home").click();
  }

  /** From the shelf, which opens at the newest, finds a story and starts it. */
  async openStory(title) {
    await this.page.locator(".shelf").waitFor();
    while (!(await this.button(title).count()))
      await this.button("Stories before").click();
    await this.button(title).click();
  }

  /** Turns to a page of the grown-ups' notebook. */
  async open(title) {
    // From the contents, which are a page of their own.
    const contents = this.button("All pages");
    if (await contents.count()) await contents.click();
    await this.button(title).click();
    await this.page.getByRole("region", { name: title, exact: true }).waitFor();
  }

  // Things to do in `grownUps`.
  skipBreak = async () => {
    await this.open("Time limits");
    await this.button("Start a sitting now").click();
  };
  erase = async () => {
    await this.open("Time limits");
    await this.button("Erase all progress").click();
    await this.page.getByText("Yes, erase everything").click();
  };
  startAt = (stage) => async () => {
    await this.open("Progress");
    await this.button("Start here").nth(STAGES[stage]).click();
  };

  /** From the street: everything is known but one kind of question, so only that is
   *  asked. Its cards get `level` and were last seen `daysAgo`, or are all new. */
  async onlyAsk(kind, { level, daysAgo = 0 } = {}) {
    await this.grownUps(this.startAt("teams"));
    await this.patchProgress(
      (p, kind, level, daysAgo) => {
        if (level === undefined)
          p.cards = p.cards.filter(([s]) => s.kind !== kind);
        const today = Math.max(...p.cards.map(([, c]) => c.last_day));
        for (const [skill, card] of p.cards) {
          const asked = skill.kind === kind;
          card.level = asked ? level : 3;
          card.last_day = asked ? today - daysAgo : today;
        }
      },
      kind,
      level,
      daysAgo,
    );
  }

  /** What is being asked now. */
  async question() {
    const play = this.page.locator("[data-kind]");
    return {
      kind: await play.getAttribute("data-kind"),
      target: await play.getAttribute("data-target"),
    };
  }

  /** Answers one question "right", "helped" or "missed". Returns its kind. */
  async answer(how, pen = this.draw) {
    const { page } = this;
    const { kind, target } = await this.question();
    const choices = page.locator("[data-kind] [data-choice]");
    const choice = (text) =>
      page.locator(`[data-kind] [data-choice="${text}"]`);
    // A new letter is shown before it is asked about.
    const asked = choices.or(page.locator("#draw")).or(this.button("Yes"));
    await asked.or(this.button("Next")).first().waitFor();
    if (!(await asked.count())) {
      await this.shot("Introduce");
      await this.button("Next").click();
    }
    await this.shot(kind);

    const slips = { right: 0, helped: 1, missed: 2 }[how];
    if (SPOKEN.includes(kind)) {
      if (how === "helped")
        await this.button(
          kind === "SayWord" ? "Hear the sounds" : "Hear the answer",
        ).click();
      await this.button(how === "missed" ? "Not yet" : "Yes").click();
    } else if (kind === "DrawLetter") {
      this.traced.push((await page.locator("#draw .guide").count()) > 0);
      for (let i = 0; i < slips; i++) {
        await this.draw(target === "l" ? "o" : "l");
        await this.button("Done").click();
      }
      if (how !== "missed") {
        await pen.call(this, target);
        await this.button("Done").click();
      }
    } else if (kind === "SpellWord") {
      const tiles = await choices.evaluateAll((els) =>
        els.map((e) => e.dataset.choice),
      );
      const bad = tiles.find((t) => !sounds(target).includes(t));
      for (let i = 0; i < slips; i++) await choice(bad).click();
      if (how !== "missed")
        for (const s of sounds(target)) await choice(s).click();
    } else {
      const wrong = page.locator(
        `[data-kind] [data-choice]:not([disabled]):not([data-choice="${target}"])`,
      );
      for (let i = 0; i < slips; i++) await wrong.first().click();
      if (how !== "missed") await choice(target).click();
    }

    await this.button("Next").waitFor();
    await this.shot(`Feedback-${how}`);
    const before = (await this.progress())?.history.length ?? 0;
    await this.button("Next").click();
    await page.waitForFunction(
      (n) =>
        JSON.parse(localStorage.getItem("lit-progress"))?.history.length === n,
      before + 1,
    );
    const { skill, outcome } = (await this.progress()).history.at(-1);
    expect({ skill, outcome }).toEqual({
      skill: { kind, target },
      outcome: OUTCOMES[how],
    });
    return kind;
  }

  /** Plays one sitting to its end, taking turns with `hows`, and looks at whatever has
   *  turned up. Returns the kinds asked. */
  async sitting(hows = ["right"], pen) {
    const kinds = [];
    await this.button("Play").click();
    // As many as there are: sittings grow with the kinds of question.
    const home = this.button("Grown-ups");
    const next = this.page.locator("[data-kind]");
    await next.waitFor();
    while (await next.count()) {
      kinds.push(await this.answer(hows[kinds.length % hows.length], pen));
      const found = this.page.locator("[data-found]");
      await next.or(home).or(found).first().waitFor();
      if (await found.count()) await this.button("Next").click();
    }
    await home.waitFor();
    return kinds;
  }

  /** Points along each stroke of a letter, in the units of letter-strokes.txt. */
  async #points(letter) {
    return this.page.evaluate(
      (paths) =>
        paths.map((d) => {
          const p = document.createElementNS(
            "http://www.w3.org/2000/svg",
            "path",
          );
          p.setAttribute("d", d);
          return Array.from({ length: 25 }, (_, i) =>
            p.getPointAtLength((p.getTotalLength() * i) / 24),
          ).map((q) => [q.x, q.y]);
        }),
      strokes[letter],
    );
  }

  /** Draws a letter neatly with the mouse. */
  async draw(letter, on = "#draw") {
    const { mouse } = this.page;
    const box = await this.page.locator(on).boundingBox();
    const at = ([x, y]) => [box.x + 60 + x * 1.6, box.y + 40 + y * 1.6];
    for (const line of await this.#points(letter)) {
      await mouse.move(...at(line[0]));
      await mouse.down();
      for (const p of line) await mouse.move(...at(p));
      await mouse.up();
    }
  }

  /**
   * Draws a letter by touch as a small child might: in a corner, small, squashed,
   * leaning and shaky, with the other hand touching the screen half way.
   */
  async drawWonky(letter) {
    const box = await this.page.locator("#draw").boundingBox();
    const cdp = await this.page.context().newCDPSession(this.page);
    const touch = (type, ...points) =>
      cdp.send("Input.dispatchTouchEvent", {
        type,
        touchPoints: points.map(([x, y], id) => ({ x, y, id })),
      });
    const hand = [box.x + box.width - 25, box.y + box.height - 25];
    const at = ([x, y], i) => [
      box.x + 12 + (x + (140 - y) * 0.15) * 0.95 + 4 * Math.sin(i / 3),
      box.y + 10 + y * 0.7 + 3 * Math.cos(i / 4),
    ];
    for (const points of await this.#points(letter)) {
      const line = points.map(at);
      await touch("touchStart", line[0]);
      for (const [i, p] of line.entries()) {
        if (i > 8 && i < 14)
          await touch(i === 9 ? "touchStart" : "touchMove", p, [
            hand[0],
            hand[1] + i / 4,
          ]);
        else if (i === 14) await touch("touchEnd", p);
        else await touch("touchMove", p);
      }
      await touch("touchEnd");
    }
    await cdp.detach();
  }
}
