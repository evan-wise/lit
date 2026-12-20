import { expect, test } from "./app.mjs";

test("a grown-up opens the stories, and the child reads one", async ({
  app,
  page,
}) => {
  await app.setUp();
  await expect(app.button("Stories"), "not until they can be read").toHaveCount(
    0,
  );
  await app.grownUps(
    () => app.open("Stories"),
    () => page.getByLabel("Open every story now").check(),
  );
  await app.button("Stories").waitFor();
  await app.shot("Home-stories");
  await app.button("Stories").click();
  await app.button("The Big Red Bus").waitFor();
  await app.shot("Shelf");
  await app.button("The Big Red Bus").click();

  const heard = (clip) =>
    page.waitForResponse((r) => r.url().includes(`/${clip}.`));
  await Promise.all([heard("word_bus"), app.button("bus").click()]);
  await Promise.all([heard("page_bus_1"), app.button("Hear it again").click()]);

  await app.button("Next").click();
  await app.button("Page back").click();
  for (let n = 1; n <= 6; n++) {
    await page.locator(`[data-page="${n}"]`).waitFor();
    await app.shot(`Story-${n}`);
    await app.button("Next").click();
  }
  await page.getByRole("img", { name: "The end" }).waitFor();
  await app.button("Next").click();
  await expect(
    page.getByText("Resting"),
    "a story counts as a sitting",
  ).toBeVisible();
  await expect(app.button("Stories")).toHaveCount(0);
});
