import { TALL, expect, test } from "./app.mjs";

// Many questions are asked here, and waiting for each to stop moving takes most of
// the time. The other tests play with everything moving.
test.use({ contextOptions: { reducedMotion: "reduce" } });
test.beforeEach(({ app }) => app.setUp());

/** Everything there is to press can be reached on the smallest phones. */
async function fitsSmallPhones(page) {
  const before = page.viewportSize();
  for (const size of [
    { width: 320, height: 568 },
    { width: 568, height: 320 },
  ]) {
    await page.setViewportSize(size);
    await page.locator("[data-kind] button").first().waitFor();
    for (const button of await page.locator("[data-kind] button").all())
      await expect(button, `${size.width} across`).toBeInViewport({
        ratio: 0.95,
      });
  }
  await page.setViewportSize(before);
}

for (const wanted of [
  "FindLetter",
  "NameLetter",
  "DrawLetter",
  "FindSound",
  "SaySound",
  "FirstSound",
  "FindCapital",
  "MatchCapital",
  "FindWord",
  "BlendWord",
  "ReadWord",
  "SayWord",
  "SpellWord",
])
  test(`${wanted} can be right, helped or missed`, async ({ app, page }) => {
    await app.onlyAsk(wanted);
    await app.button("Play").click();
    for (const how of ["right", "helped", "missed"]) {
      await fitsSmallPhones(page);
      expect(await app.answer(how)).toBe(wanted);
      if (how === "missed") await fitsSmallPhones(page);
    }
  });

test("a big letter is shown beside its small one, and then found", async ({
  app,
  page,
}) => {
  await app.onlyAsk("FindCapital");
  await app.button("Play").click();
  const { target } = await app.question();
  await expect(app.button(`Hear little ${target}`)).toBeVisible();
  await app.button("Next").click();
  const right = page.locator(`[data-choice="${target}"]`);
  await expect(right).toHaveAccessibleName(target.toUpperCase());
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
