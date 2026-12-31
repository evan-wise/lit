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
  return remember(await app.progress());
}
/** Or as it was learned before. The first place comes with it, as most look there. */
export const remember = (known) => {
  expert = { ...known, place: 0 };
  return known;
};

const open = (app, progress, colour) =>
  app.startWith({
    "lit-family": FAMILY,
    "lit-progress": progress,
    ...(colour && { "lit-colour": colour }),
  });
const today = () =>
  Math.floor((Date.now() / 60000 - new Date().getTimezoneOffset()) / 1440);
/** Ready to play, some way into today. */
const REST = { day: today(), sessions: 0, done: 0, rest_until: 0 };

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
/** Parties take turns with the number of answers ever given, `trial`: the family at 0,
 *  crayons at 3, paint at 6, the train at 9, paper at 12 and books at 15. Toys too:
 *  blocks at 0, books at 3, wagons at 6 and drawings at 9. */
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
  await app.openStory(story);
  for (let i = 1; i < page; i++) {
    await app.button("Next").click();
    await app.page.locator(`[data-page="${i + 1}"]`).waitFor();
  }
};

/** The last answer of a sitting has been given, and something has turned up. */
const found = (saved) => async (app, colour) => {
  const today = { ...REST, done: 15, length: 16 };
  await open(app, { ...expert, ...saved, today }, colour);
  await app.button("Play").locator("visible=true").click();
  await app.answer("right");
  await app.page.locator("[data-found]").waitFor();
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
  await app.page.getByRole("region").waitFor();
  if (title) await app.open(title);
};

export const SCENES = {
  home: (app, c) => open(app, expert, c),
  "home-noon": (app, c) =>
    open(app, { ...expert, today: { ...REST, sessions: 1 } }, c),
  "home-evening": (app, c) =>
    open(app, { ...expert, today: { ...REST, sessions: 2 } }, c),
  "home-seaside": (app, c) => open(app, { ...expert, place: 1 }, c),
  "home-woods": (app, c) => open(app, { ...expert, place: 2 }, c),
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
  "dress-up": async (app, c) => {
    await open(
      app,
      { ...expert, found: 13, outfit: { hat: 5, glasses: 1 } },
      c,
    );
    await app.button("Choose a colour").click();
    await app.button("Dress up Wiz").click();
  },
  painting: async (app, c) => {
    await open(app, expert, c);
    await app.button("Choose a colour").click();
    await app.button("Paint a picture").click();
    await app.page.locator(".crayons").waitFor();
    await app.ready();
    await app.draw("w", "#paint");
  },
  // At the end of a sitting.
  "found-hat": found({ place: 2, found: 0 }),
  "found-glasses": found({ place: 2, found: 4 }),
  "found-seaside": found({ place: 0, found: 13 }),
  "found-woods": found({ place: 1, found: 13 }),
  letters: choose("FindLetter", "a", 0),
  "letters-books": choose("FindLetter", "a", 3),
  "letters-wagons": choose("FindLetter", "a", 6),
  "letters-drawings": choose("FindLetter", "a", 9),
  first: choose("FirstSound", "g"),
  blend: choose("BlendWord", "sun", 9),
  read: choose("ReadWord", "cat"),
  spell: ask("SpellWord", "dog", 1, 0),
  "spell-train": ask("SpellWord", "dog", 1, 3),
  trace: ask("DrawLetter", "m", undefined, 0),
  chalk: ask("DrawLetter", "m", undefined, 3),
  say: ask("SayWord", "bus", 1),
  meet: ask("FindLetter", "s"),
  "right-cat": answered("cat", 0),
  "right-bus": answered("bus", 3),
  "right-sun": answered("sun", 6),
  "right-dog": answered("dog", 12),
  "right-hen": answered("hen", 9),
  "right-pig": answered("pig", 15),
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
  "gate-wrong": async (app, c) => {
    await open(app, expert, c);
    await app.button("Grown-ups").click();
    await app.type("0000");
  },
  notebook: notebook(),
  "notebook-progress": notebook("Progress"),
  "notebook-family": notebook("Your family"),
  voice: async (app, c) => {
    await notebook("Wiz's voice")(app, c);
    await app.page
      .getByRole("button", { name: /record/i })
      .first()
      .click();
  },
};
