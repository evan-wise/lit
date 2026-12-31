import { PIN, expect, test } from "./app.mjs";

test("a grown-up sets the app up, then the child picks a colour", async ({
  app,
  page,
}) => {
  await page.goto("./");
  await app.button("Mom and Dad").waitFor();
  await app.shot("Setup-household");
  await app.button("Mom and Dad").click();
  await app.button("Back").click();
  await app.button("Two moms").click();
  await app.button("Grown-up 2").click();
  await app.button("Headscarf").click();
  await app.button("Skin 6").click();
  await app.shot("Setup-grown-ups");
  await app.button("Next").click();

  await app.type(PIN);
  await app.type("1111");
  await expect(page.getByText("Those two were different")).toBeVisible();
  await app.shot("Setup-pin");
  await app.type(PIN);
  await app.type(PIN);

  await page.getByLabel("First name").waitFor();
  await expect(app.button("Next"), "a name is needed").toHaveCount(0);
  await page.getByLabel("First name").fill("  Zara ");
  await app.shot("Setup-name");
  await app.button("Next").click();

  await app.button("Bunches").click();
  await expect(app.button("Beard"), "not for children").toHaveCount(0);
  await app.shot("Setup-child");
  expect(await app.family(), "nothing is kept until the end").toBeNull();
  await app.button("Next").click();

  await app.button("blue").waitFor();
  await expect(app.button("Done"), "a colour must be chosen first").toHaveCount(
    0,
  );
  await app.shot("Colours-first");
  await app.button("blue").click();
  await app.button("Done").click();
  await app.button("Play").waitFor();
  await app.shot("Home");

  const family = await app.family();
  const [child] = family.children;
  expect([child.name, family.pin, child.look.hair]).toEqual([
    "Zara",
    PIN,
    "Bunches",
  ]);
  expect(family.grown_ups.map((g) => [g.role, g.look.hair])).toEqual([
    ["Mom", "Long"],
    ["Mom", "Headscarf"],
  ]);
});

test("the other tests start with what setup saves", async ({ app, page }) => {
  const saved = async () => [
    await app.family(),
    await app.progress(),
    await page.evaluate(() => localStorage.getItem("lit-colour")),
  ];
  await app.setUpByHand();
  const byHand = await saved();
  await app.setUp();
  expect(await saved()).toEqual(byHand);
});

test("the child's colour is remembered and can be changed", async ({
  app,
  page,
}) => {
  await app.setUp();
  await page.reload();
  await app.button("Choose a colour").click();
  await expect(app.button("blue")).toHaveAttribute("aria-pressed", "true");
  await app.button("pink").click();
  await app.shot("Colours");
  await app.button("Home").click();
  await app.button("Play").waitFor();
  const favourite = await page
    .locator(".app")
    .evaluate((e) => e.style.getPropertyValue("--p0"));
  expect(favourite).toMatch(/^#ff7[ab]b[789]$/);
});
