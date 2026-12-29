// Every screen worth looking at, and the quickest way to it. Nothing here is a
// test: `e2e` checks that the app works, this only shows how it looks.
import { PIN } from "../../e2e/app.mjs";

const look = (hair, hair_colour, clothes, more = {}) => ({
  skin: 2,
  hair,
  hair_colour,
  clothes,
  glasses: false,
  beard: false,
  ...more,
});
const FAMILY = {
  children: [
    { id: 0, name: "Zara", look: look("Bunches", 1, 2) },
    { id: 1, name: "Bo", look: look("Afro", 0, 5, { skin: 4 }) },
  ],
  playing: 0,
  next_child: 2,
  grown_ups: [
    { role: "Mom", look: look("Long", 2, 0) },
    { role: "Dad", look: look("Parted", 1, 5, { beard: true }) },
  ],
  pin: PIN,
};
const NEW = {
  version: 1,
  listener: "GrownUp",
  all_stories: false,
  calm: false,
  initial: "z",
  cards: [],
  history: [],
  trial: 0,
  today: { day: 0, sessions: 0, done: 0, rest_until: 0 },
};

/** A child who knows everything before `teams`. Learned from the app itself, so
 *  that it never goes out of date. */
let expert;
export async function learn(app, colour) {
  await open(app, NEW, colour);
  await app.grownUps(app.startAt("teams"));
  expert = await app.progress();
}

const open = (app, progress, colour) =>
  app.startWith({
    "lit-family": FAMILY,
    "lit-progress": progress,
    ...(colour && { "lit-colour": colour }),
  });
const today = () => Math.floor(Date.now() / 86400000);

/** Everything known but one question, which is new or, with `level`, is not. */
const ask = (kind, target, level, trial) => async (app, colour) => {
  const day = expert.cards[0][1].last_day;
  const cards = expert.cards
    .filter(([s]) => s.kind !== kind || s.target !== target || level)
    .map(([s, c]) => [
      s,
      s.kind === kind && s.target === target
        ? { ...c, level, last_day: day - 60 }
        : c,
    ]);
  const saved = { ...expert, initial: null, cards };
  await open(app, { ...saved, trial: trial ?? saved.trial }, colour);
  await app.button("Play").click();
  await app.page.locator("[data-kind]").waitFor();
};
const choose = (kind, target, trial) => async (app, colour) => {
  await ask(kind, target, 1, trial)(app, colour);
  await app.page.locator(`[data-choice="${target}"]`).waitFor();
};
/** Parties take turns with the number of answers ever given, `trial`: the family at
 *  0, paint at 3, paper at 6. */
const answered = (target, trial) => async (app, colour) => {
  await choose("ReadWord", target, trial)(app, colour);
  // By script, as nothing is in its place yet while a film holds it still.
  await app.page
    .locator(`[data-choice="${target}"]`)
    .evaluate((b) => b.click());
  await app.page.locator(".answer").waitFor();
};
const missed = (target) => async (app, colour) => {
  await choose("ReadWord", target)(app, colour);
  for (let i = 0; i < 2; i++)
    await app.page
      .locator(
        `[data-choice]:not([disabled]):not([data-choice="${target}"]):visible`,
      )
      .first()
      .evaluate((b) => b.click());
  await app.page.locator(".answer").waitFor();
};
const read = (story, page) => async (app, colour) => {
  await open(app, { ...expert, all_stories: true }, colour);
  await app.button("Stories").locator("visible=true").click();
  await app.button(story).click();
  for (let i = 1; i < page; i++) {
    await app.button("Next").click();
    await app.page.locator(`[data-page="${i + 1}"]`).waitFor();
  }
};

/** Setting up, by pressing these. Digits are typed, and "Zara" is the name. */
const setUp =
  (...presses) =>
  async (app) => {
    await app.page.goto("./");
    for (const press of presses) {
      if (/^\d+$/.test(press)) await app.type(press);
      else if (press === "Zara")
        await app.page.getByLabel("First name").fill(press);
      else await app.button(press).click();
    }
    await app.page.locator(".adult").waitFor();
  };
const notebook = (title) => async (app, colour) => {
  await open(app, expert, colour);
  await app.button("Grown-ups").click();
  await app.type(PIN);
  if (title) await app.open(title);
};

export const SCENES = {
  home: (app, c) => open(app, expert, c),
  "home-new": (app, c) => open(app, NEW, c),
  "home-rest": (app, c) =>
    open(
      app,
      {
        ...expert,
        today: {
          day: today(),
          sessions: 1,
          done: 0,
          rest_until: Math.floor(Date.now() / 1000) + 2400,
        },
      },
      c,
    ),
  "home-night": (app, c) =>
    open(
      app,
      {
        ...expert,
        today: { day: today(), sessions: 9, done: 0, rest_until: 0 },
      },
      c,
    ),
  colours: async (app, c) => {
    await open(app, expert, c);
    await app.button("Choose a colour").click();
  },
  letters: choose("FindLetter", "a"),
  first: choose("FirstSound", "g"),
  blend: choose("BlendWord", "sun"),
  read: choose("ReadWord", "cat"),
  spell: ask("SpellWord", "dog", 1),
  trace: ask("DrawLetter", "m"),
  say: ask("SayWord", "bus", 1),
  meet: ask("FindLetter", "s"),
  "right-cat": answered("cat", 0),
  "right-bus": answered("bus", 3),
  "right-sun": answered("sun", 6),
  "right-dog": answered("dog", 3),
  missed: missed("cat"),
  shelf: async (app, c) => {
    await open(app, { ...expert, all_stories: true }, c);
    await app.button("Stories").locator("visible=true").click();
  },
  story: read("Wiz in a Mug", 2),

  // What grown-ups see.
  household: setUp(),
  "grown-ups": setUp("Mom and Dad"),
  pin: setUp("Mom and Dad", "Next"),
  name: setUp("Mom and Dad", "Next", PIN, PIN),
  child: setUp("Mom and Dad", "Next", PIN, PIN, "Zara", "Next"),
  gate: async (app, c) => {
    await open(app, expert, c);
    await app.button("Grown-ups").click();
    await app.button(PIN[0]).click();
  },
  notebook: notebook(),
  "notebook-family": notebook("Your family"),
  voice: async (app, c) => {
    await notebook("Wiz's voice")(app, c);
    await app.page
      .getByRole("button", { name: /record/i })
      .first()
      .click();
  },
};
