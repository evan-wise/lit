import { expect, test } from "./app.mjs";

// Whole days of questions. The other tests play with everything moving.
test.use({ contextOptions: { reducedMotion: "reduce" } });

test("a day is three sittings with breaks, unless a grown-up allows more", async ({
  app,
  page,
}) => {
  await app.setUp();
  await app.sitting(["right", "helped", "right", "missed"]);
  const first = (await app.progress()).history[0].skill.target;
  expect(first, "their own letter comes first").toBe("z");
  await expect(page.getByText("Resting")).toBeVisible();
  await app.shot("Resting");
  await page.reload();
  await expect(
    page.getByText("Resting"),
    "closing the app is no way round it",
  ).toBeVisible();

  // As if the second had been played as well.
  await app.patchProgress((p) => {
    p.today.sessions = 2;
  });
  await app.grownUps(app.skipBreak);
  await app.sitting();
  await expect(page.getByText("All done for today")).toBeVisible();
  await app.shot("DoneForToday");
  await app.grownUps(app.skipBreak);
  await expect(app.button("Play")).toBeVisible();
});

test("breaks end by themselves, and a new day starts afresh", async ({
  app,
  page,
}) => {
  await page.clock.install({ time: new Date("2026-03-02T09:00:00") });
  const later = async (time) => {
    await page.clock.setFixedTime(new Date(time));
    await page.reload();
  };
  await app.setUp();
  await app.sitting();
  await later("2026-03-02T09:50:00");
  await expect(page.getByText(/^Resting: \d+ min$/)).toBeVisible();
  await expect(app.button("Closed")).toBeVisible();
  await later("2026-03-02T10:30:00");
  await expect(app.button("Play")).toBeVisible();
  // As if two more sittings had been played.
  await app.patchProgress((p) => {
    p.today.sessions = 3;
  });
  await later("2026-03-02T23:50:00");
  await expect(page.getByText("All done for today")).toBeVisible();
  await later("2026-03-03T07:00:00");
  await app.sitting();
});

test("a child can stop in the middle and go on later", async ({
  app,
  page,
}) => {
  await app.setUp();
  await app.button("Play").click();
  for (let i = 0; i < 3; i++) await app.answer("right");
  await page.locator("[data-kind]").waitFor();
  await app.button("Home").click();
  expect((await app.progress()).history, "only answers count").toHaveLength(3);
  await page.reload();
  await app.button("Play").click();
  for (let i = 3; i < 10; i++) await app.answer("right");
  await expect(page.getByText("Resting")).toBeVisible();
});
