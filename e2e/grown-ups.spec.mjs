import { PIN, expect, test } from "./app.mjs";

test.beforeEach(({ app }) => app.setUp());

test("the grown-ups' page stays shut without the PIN", async ({
  app,
  page,
}) => {
  const books = page.locator("details");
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
  await expect(books).toHaveCount(0);
  await page.keyboard.type(PIN);
  await expect(books).not.toHaveCount(0);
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
  await expect(page.locator("details")).not.toHaveCount(0);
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
