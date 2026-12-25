import { QUESTIONS, STAGES, TALL, expect, test } from "./app.mjs";

// Many questions are asked here, and waiting for each to stop moving takes most of
// the time. The other tests play with everything moving.
test.use({ contextOptions: { reducedMotion: "reduce" } });
test.beforeEach(({ app }) => app.setUp());

for (const wanted of [
  "FindLetter",
  "NameLetter",
  "DrawLetter",
  "FindSound",
  "SaySound",
  "FirstSound",
  "FindWord",
  "BlendWord",
  "ReadWord",
  "SayWord",
  "SpellWord",
])
  test(`${wanted} can be right, helped or missed`, async ({ app }) => {
    await app.onlyAsk(wanted);
    await app.button("Play").click();
    for (const how of ["right", "helped", "missed"])
      expect(await app.answer(how)).toBe(wanted);
  });

test.describe("on a phone", () => {
  test.use({ viewport: TALL });

  test("wonky letters in the corner count first time", async ({ app }) => {
    await app.onlyAsk("DrawLetter");
    await app.button("Play").click();
    for (let i = 0; i < 5; i++)
      expect(await app.answer("right", app.drawWonky)).toBe("DrawLetter");
  });
});

test("a new letter is traced, and later drawn from memory", async ({ app }) => {
  await app.onlyAsk("DrawLetter");
  await app.button("Play").click();
  await app.answer("right");
  await app.button("Home").click();
  // As if the letters had been learned a month ago.
  await app.onlyAsk("DrawLetter", { level: 3, daysAgo: 30 });
  await app.button("Play").click();
  await app.answer("right");
  expect(app.traced).toEqual([true, false]);
});

test.describe("on a very small phone", () => {
  for (const viewport of [
    { width: 320, height: 568 },
    { width: 568, height: 320 },
  ])
    for (const stage of Object.keys(STAGES))
      test(`${stage} fit ${viewport.width} across`, async ({ app, page }) => {
        await page.setViewportSize(viewport);
        const seen = new Set();
        await app.grownUps(app.startAt(stage));
        await app.button("Play").click();
        for (let i = 0; i < QUESTIONS; i++) {
          const { kind } = await app.question();
          if (!seen.has(kind)) {
            seen.add(kind);
            for (const button of await page.locator("[data-kind] button").all())
              await expect(button, kind).toBeInViewport({ ratio: 0.95 });
          }
          await app.answer("right");
        }
        expect(seen.size).toBeGreaterThan(1);
      });
});

test("the question is said, and said again when asked", async ({
  app,
  page,
}) => {
  const heard = [];
  page.on("request", (r) => {
    const clip = r.url().match(/voice\/(\w+)[^/]*\.mp3/);
    if (clip) heard.push(clip[1]);
  });
  await app.onlyAsk("FindSound", { level: 1, daysAgo: 1 });
  await app.button("Play").click();
  const { target } = await app.question();
  const said = () => heard.filter((c) => c === `sound_${target}`).length;
  await expect.poll(said).toBeGreaterThan(0);
  const before = said();
  await app.button("Hear it again").click();
  await expect.poll(said).toBeGreaterThan(before);
});
