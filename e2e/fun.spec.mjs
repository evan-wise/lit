// What turns up as a child learns, dressing Wiz up, and painting.
import { TALL, expect, test } from "./app.mjs";

const found = (page) => page.locator("[data-found]");

/** One answer from the end of a sitting, with everything known but words. */
async function nearlyDone(app, saved) {
  await app.setUp();
  await app.grownUps(app.startAt("teams"));
  await app.patchProgress((p, saved) => {
    const day = Math.max(...p.cards.map(([, c]) => c.last_day));
    p.today = { day, sessions: 0, done: 15, rest_until: 0, length: 16 };
    Object.assign(p, saved);
  }, saved);
  await app.button("Play").click();
  await app.answer("right");
}

test("a new place turns up, and the old one can be visited", async ({
  app,
  page,
}) => {
  await nearlyDone(app, { place: 0, found: 13 });
  await expect(found(page)).toHaveAttribute("data-found", /Seaside/);
  await app.shot("Found-place");
  await app.button("Next").click();
  const place = page.locator("[data-place]");
  await expect(place).toHaveAttribute("data-place", "Seaside");
  expect((await app.progress()).place).toBe(1);

  await app.button("Another place").click();
  await expect(place).toHaveAttribute("data-place", "Street");
  await app.button("Another place").click();
  await expect(place).toHaveAttribute("data-place", "Seaside");
});

test("Wiz keeps on what turns up, and can be dressed up", async ({
  app,
  page,
}) => {
  await nearlyDone(app, { place: 2, found: 0 });
  await expect(found(page)).toHaveAttribute("data-found", /Party/);
  await app.shot("Found-hat");
  await app.button("Next").click();
  await expect(page.locator(".street .hat").first()).toBeAttached();

  await app.button("Choose a colour").click();
  await app.button("Dress up Wiz").click();
  const hat = app.button("Party hat");
  await expect(hat).toHaveAttribute("aria-pressed", "true");
  await expect(page.locator(".pegs button"), "only what is found").toHaveCount(
    1,
  );
  await hat.click();
  await expect(hat).toHaveAttribute("aria-pressed", "false");
  await expect(page.locator(".model .hat")).toHaveCount(0);
  await hat.click();
  await expect(page.locator(".model .hat")).toHaveCount(1);
  await app.button("Home").click();
  await page.reload();
  await expect(page.locator(".street .hat").first()).toBeAttached();
});

test("nothing hints at what has not turned up", async ({ app }) => {
  await app.setUp();
  await expect(app.button("Another place")).toHaveCount(0);
  await app.button("Choose a colour").click();
  await app.button("Paint a picture").waitFor();
  await expect(app.button("Dress up Wiz")).toHaveCount(0);
});

test.describe("painting", () => {
  test.use({ viewport: TALL });

  test("a picture stays until there is new paper", async ({ app, page }) => {
    const painted = () =>
      page.locator("#paint").evaluate((c) => {
        const { data } = c
          .getContext("2d")
          .getImageData(0, 0, c.width, c.height);
        let n = 0;
        for (let i = 3; i < data.length; i += 4) n += data[i] > 0;
        return n;
      });
    const open = async () => {
      await app.button("Choose a colour").click();
      await app.button("Paint a picture").click();
      await app.button("New paper").waitFor();
      await app.ready();
    };
    await app.setUp();
    await open();
    expect(await painted()).toBe(0);
    await app.draw("w", "#paint");
    const first = await painted();
    expect(first).toBeGreaterThan(500);
    await app.button("Home").click();

    await open();
    await expect.poll(painted).toBe(first);
    await app.button("Rub out").click();
    await app.draw("w", "#paint");
    expect(await painted()).toBeLessThan(first / 10);
    await app.button("New paper").click();
    await expect.poll(painted).toBe(0);
    // Nothing of it is kept.
    const saved = await page.evaluate(() => Object.keys(localStorage));
    expect(saved.sort()).toEqual(["lit-colour", "lit-family", "lit-progress"]);
  });
});
