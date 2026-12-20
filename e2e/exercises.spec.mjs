import { QUESTIONS, TALL, expect, test } from "./app.mjs";

// Many questions are asked here, and waiting for each to stop moving takes most of
// the time. The other tests play with everything moving.
test.use({ contextOptions: { reducedMotion: "reduce" } });
test.beforeEach(({ app }) => app.setUp());

/** The stage each kind of question is met in. */
const KINDS = {
  FindLetter: "letters",
  NameLetter: "letters",
  DrawLetter: "letters",
  FindSound: "sounds",
  SaySound: "sounds",
  FirstSound: "sounds",
  BlendWord: "blending",
  ReadWord: "words",
  SayWord: "words",
  SpellWord: "words",
};

for (const [wanted, stage] of Object.entries(KINDS)) {
  test(`${wanted} can be right, helped or missed`, async ({ app }) => {
    const left = ["missed", "helped", "right"];
    await app.grownUps(app.startAt(stage));
    for (let sitting = 0; left.length; sitting++) {
      expect(sitting, `too few ${wanted} questions`).toBeLessThan(6);
      if (sitting) await app.grownUps(app.skipBreak);
      await app.button("Play").click();
      for (let i = 0; i < QUESTIONS && left.length; i++) {
        const { kind } = await app.question();
        await app.answer((kind === wanted && left.pop()) || "right");
      }
    }
  });
}

test.describe("on a phone", () => {
  test.use({ viewport: TALL });

  test("wonky letters in the corner count first time", async ({ app }) => {
    let drawn = 0;
    for (let sitting = 0; drawn < 5; sitting++) {
      expect(sitting, "too few letters to draw").toBeLessThan(10);
      if (sitting) await app.grownUps(app.skipBreak);
      const kinds = await app.sitting(["right"], app.drawWonky);
      drawn += kinds.filter((k) => k === "DrawLetter").length;
    }
  });
});

test("a new letter is traced, and later drawn from memory", async ({
  app,
  page,
}) => {
  while (!app.traced.length) {
    await app.sitting();
    await app.grownUps(app.skipBreak);
  }
  expect(app.traced[0]).toBe(true);

  await app.grownUps(app.erase, app.startAt("sounds"));
  // As if the letters had been learned a month ago.
  await page.evaluate(() => {
    const p = JSON.parse(localStorage.getItem("lit-progress"));
    for (const [skill, card] of p.cards)
      if (skill.kind === "DrawLetter") card.last_day -= 30;
    localStorage.setItem("lit-progress", JSON.stringify(p));
  });
  await page.reload();
  app.traced = [];
  await app.sitting();
  expect(app.traced[0]).toBe(false);
});
