// The street a child comes home to.
import { TALL, WIDE, expect, test } from "./app.mjs";

const SCREENS = [
  { width: 320, height: 568 },
  { width: 568, height: 320 },
  { width: 360, height: 740 },
  TALL,
  { width: 844, height: 390 },
  { width: 768, height: 1024 },
  WIDE,
];

test("a break ends by itself while the app stays open", async ({
  app,
  page,
}) => {
  await page.clock.install({ time: new Date("2026-03-02T09:00:00") });
  await app.setUp();
  await app.sitting();
  await expect(page.getByText("Resting: 60 min")).toBeVisible();
  await page.clock.fastForward("20:00");
  await expect(page.getByText(/^Resting: (39|40) min$/)).toBeVisible();
  await page.clock.fastForward("41:00");
  await expect(app.button("Play")).toBeVisible();
  await expect(page.getByText("Resting")).toHaveCount(0);
});

test("morning comes while the app stays open", async ({ app, page }) => {
  await page.clock.install({ time: new Date("2026-03-02T23:00:00") });
  await app.setUp();
  await app.patchProgress((p) => {
    p.today = { day: p.today.day, sessions: 3, done: 0, rest_until: 0 };
    // The day as the family sees it.
    const now = new Date();
    p.today.day = Math.floor(
      (now.getTime() / 60_000 - now.getTimezoneOffset()) / 1440,
    );
  });
  await expect(page.getByText("All done for today")).toBeVisible();
  await page.clock.fastForward("01:30:00");
  await expect(app.button("Play")).toBeVisible();
});

test("the name, the door and the family never cover each other", async ({
  app,
  page,
}) => {
  await app.setUp("Alexandrina");
  await app.patchProgress((p) => {
    p.all_stories = true;
  });
  const apart = (a, b) =>
    a.x + a.width <= b.x + 1 ||
    b.x + b.width <= a.x + 1 ||
    a.y + a.height <= b.y + 1 ||
    b.y + b.height <= a.y + 1;
  for (const size of SCREENS) {
    await page.setViewportSize(size);
    const at = `${size.width} by ${size.height}`;
    const name = page.locator(".name-sign .lettering");
    await expect(name).toBeInViewport({ ratio: 1 });
    const boxes = {
      name: await name.boundingBox(),
      palette: await app.button("Choose a colour").boundingBox(),
      child: await app.button("Alexandrina").boundingBox(),
      grownUps: await app.button("Grown-ups").boundingBox(),
      // The opening, without the door that stands out from it.
      door: await page
        .locator('[aria-label="Play"] rect')
        .locator("visible=true")
        .boundingBox(),
      stories: await app
        .button("Stories")
        .locator("visible=true")
        .boundingBox(),
    };
    const all = Object.entries(boxes);
    for (const [i, [a, first]] of all.entries())
      for (const [b, second] of all.slice(i + 1))
        expect(apart(first, second), `${a} and ${b} at ${at}`).toBe(true);
    // The child looks over the ledge, with clothes in sight and hands on it.
    const ledge = await page.locator(".ledge").boundingBox();
    const { child, grownUps, palette } = boxes;
    expect(Math.abs(child.y + child.height - ledge.y), at).toBeLessThan(
      Math.max(8, Math.min(size.width, size.height) * 0.02),
    );
    // The two ways out of the street are level, one in each top corner.
    expect(Math.abs(grownUps.y - palette.y), at).toBeLessThan(2);
    expect(grownUps.x + grownUps.width, at).toBeGreaterThan(size.width * 0.9);
  }
});

test("everything works from a keyboard", async ({ app, page }) => {
  await app.setUp();
  await app.button("Zara").click(); // A press before must not get in the way.
  const press = async (thing, key) => {
    await thing.waitFor();
    await app.ready();
    await thing.focus();
    await page.keyboard.press(key);
  };
  await press(app.button("Play"), "Enter");
  await app.button("Next").waitFor();
  await press(app.button("Next"), "Enter");
  const { target } = await app.question();
  await press(page.locator(`[data-choice="${target}"]`), "Space");
  await press(app.button("Next"), "Enter");
  await expect.poll(async () => (await app.progress()).history.length).toBe(1);
  await press(app.button("Home"), "Enter");
  await press(app.button("Play"), "Space");
  await page.locator("[data-kind]").waitFor();
});

test("damaged saves never stop the app from opening", async ({ app, page }) => {
  await app.setUp();
  await page.evaluate(() => {
    localStorage.setItem("lit-progress", '{"version":1,"cards":[[');
    localStorage.setItem("lit-colour", "a sort of blue");
  });
  await page.reload();
  await app.button("blue").click();
  await app.button("Done").click();
  await expect(app.button("Zara"), "the family is untouched").toBeVisible();
  await page.evaluate(() => localStorage.setItem("lit-family", "nonsense"));
  await page.reload();
  await expect(app.button("Mom and Dad"), "set up again").toBeVisible();
});
