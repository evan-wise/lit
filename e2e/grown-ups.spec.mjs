import { expect, PIN, test } from "./app.mjs";

test.beforeEach(({ app }) => app.setUp());

test("the grown-ups' page stays shut without the PIN", async ({
  app,
  page,
}) => {
  const pages = page.getByRole("region");
  const typed = (n) => page.getByRole("status", { name: `${n} of 4 numbers` });
  await app.button("Grown-ups").click();
  await app.shot("Gate");
  await app.type("0000");
  await expect(page.getByText("That's not it")).toBeVisible();
  await page.keyboard.type("12");
  await page.keyboard.press("Backspace");
  await page.keyboard.type("58"); // 1580, once the 0 is typed
  await expect(typed(3)).toBeVisible();
  await page.keyboard.type("0");
  await expect(typed(0)).toBeVisible();
  await expect(pages).toHaveCount(0);
  await page.keyboard.type(PIN);
  await expect(pages).not.toHaveCount(0);
});

test("the notebook opens at its contents, and turns page by page", async ({
  app,
  page,
}) => {
  const open = page.getByRole("region");
  await app.button("Grown-ups").click();
  await app.type(PIN);
  await expect(open).toHaveAccessibleName("For grown-ups");
  await app.button("Progress").click();
  await expect(open).toHaveAccessibleName("Progress");
  await app.button("Turn to Stories").click();
  await expect(open).toHaveAccessibleName("Stories");
  await app.button("Turn back to Progress").click();
  await expect(open).toHaveAccessibleName("Progress");
  for (const name of ["Time limits", "Saying it aloud"]) {
    await app.open(name);
    await expect(open, "one page at a time").toHaveCount(1);
  }
});

for (const [width, height] of [
  [320, 568],
  [568, 320],
])
  test(`every page fits a phone ${width} across`, async ({ app, page }) => {
    await page.setViewportSize({ width, height });
    await app.button("Grown-ups").click();
    await app.type(PIN);
    const sheet = page.getByRole("region");
    const fits = async (name) => {
      const spare = await sheet.evaluate((e) => e.scrollWidth - e.clientWidth);
      expect(spare, name).toBeLessThan(2);
    };
    await fits("the contents");
    const names = await page
      .locator(".contents button")
      .evaluateAll((all) => all.map((b) => b.getAttribute("aria-label")));
    expect(names).toHaveLength(7);
    for (const name of names) {
      await app.open(name);
      await fits(name);
    }
  });

test("settings are remembered", async ({ app, page }) => {
  const SETTINGS = [
    ["Stories", "Open every story now"],
    ["Saying it aloud", "Leave these questions out"],
    ["Sounds and movement", "Keep things calm"],
  ];
  const each = (act) =>
    SETTINGS.map(([where, label]) => async () => {
      await app.open(where);
      await act(page.getByLabel(label));
    });
  await app.grownUps(...each((box) => box.check()));
  await page.reload();
  await app.grownUps(...each((box) => expect(box).toBeChecked()));
  await app.grownUps(...each((box) => box.uncheck()));
  await page.reload();
  await app.grownUps(...each((box) => expect(box).not.toBeChecked()));
});

test("a sum replaces a forgotten PIN", async ({ app, page }) => {
  await app.button("Grown-ups").click();
  await app.button("Forgot your PIN?").click();
  await app.shot("Gate-forgotten");
  const sum = await page
    .getByRole("img", { name: /^What is/ })
    .getAttribute("aria-label");
  const [a, b] = sum.match(/\d+/g);
  await page.keyboard.type(String(a * b));
  await page.getByText("numbers that open the grown-ups' page").waitFor();
  await app.type("1470");
  await app.type("1470");
  await app.button("Home").click();
  expect((await app.family()).pin).toBe("1470");
  await app.button("Grown-ups").click();
  await page.keyboard.type("1470");
  await expect(page.getByRole("region")).not.toHaveCount(0);
});

test("the PIN can be changed", async ({ app }) => {
  await app.grownUps(
    () => app.open("Your family"),
    () => app.button("Change the PIN").click(),
    () => app.type("1470"),
    () => app.type("1470"),
  );
  expect((await app.family()).pin).toBe("1470");
});

test("the child's name can be changed, or left alone", async ({
  app,
  page,
}) => {
  await app.grownUps(
    () => app.open("Your family"),
    () => app.button("Change Zara's name or picture").click(),
    () => app.button("Back").click(),
    () => app.open("Your family"),
    () => app.shot("GrownUps-Your"),
    () => app.button("Change Zara's name or picture").click(),
    () => page.getByLabel("First name").fill("Émile"),
    () => app.button("Next").click(),
    () => app.button("Next").click(),
    async () => {
      await app.open("Your family");
      await app.button("Change Émile's name or picture").waitFor();
      expect((await app.progress()).initial, "Lit does not teach É").toBeNull();
    },
    () => app.button("Change Émile's name or picture").click(),
    () => page.getByLabel("First name").fill("Zara"),
    () => page.keyboard.press("Enter"),
    () => app.button("Next").click(),
  );
  expect((await app.progress()).initial).toBe("z");
});

test("questions said out loud can be left out", async ({ app, page }) => {
  const choice = page.getByLabel("Leave these questions out");
  const leaveOut = () => app.open("Saying it aloud");
  // Three things to say are due, and would be asked first.
  await app.patchProgress((p) => {
    const card = { level: 0, last_trial: 0, last_day: 0 };
    p.cards = [
      ["NameLetter", "m"],
      ["SaySound", "s"],
      ["SayWord", "cat"],
    ].map(([kind, target]) => [{ kind, target }, card]);
  });
  await app.grownUps(app.startAt("words"), leaveOut, () => choice.check());
  const kinds = await app.sitting();
  expect(kinds).not.toContain("SayWord");
  expect(kinds).not.toContain("SaySound");
  expect(kinds).not.toContain("NameLetter");

  // Erasing forgets what was learned, but not this choice, and only after a yes.
  await app.grownUps(
    () => app.open("Time limits"),
    () => app.button("Erase all progress").click(),
    () => app.button("No, keep it").click(),
  );
  expect((await app.progress()).history).toHaveLength(kinds.length);
  await app.grownUps(app.erase);
  expect((await app.progress()).history).toHaveLength(0);
  await page.reload();
  await app.grownUps(
    () => app.open("Saying it aloud"),
    () => expect(choice).toBeChecked(),
  );
});

test("a favourite colour need not be on the palette", async ({ app, page }) => {
  const favourite = () =>
    page
      .locator(".app")
      .evaluate((e) => e.style.getPropertyValue("--p0").trim());
  const blue = await favourite();
  await app.grownUps(
    () => app.open("Your family"),
    () =>
      page
        .getByLabel("A favorite color that isn't on the palette")
        .fill("#8a2be2"),
  );
  const purple = await favourite();
  expect(purple).not.toBe(blue);
  await page.reload();
  await app.button("Play").waitFor();
  expect(await favourite()).toBe(purple);
});

test("the grown-ups can be changed", async ({ app }) => {
  await app.grownUps(
    () => app.open("Your family"),
    () => app.button("Change the grown-ups").click(),
    () => app.button("Two dads").click(),
    () => app.button("Next").click(),
  );
  const { grown_ups, children } = await app.family();
  expect(grown_ups.map((g) => g.role)).toEqual(["Dad", "Dad"]);
  expect(children[0].name, "the child stays").toBe("Zara");
});
