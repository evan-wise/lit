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

test("stories open as a child learns, and stopping early costs nothing", async ({
  app,
  page,
}) => {
  await app.setUp();
  await app.grownUps(app.startAt("words"));
  await expect(
    app.button("Stories"),
    "sounds alone are not enough",
  ).toHaveCount(0);
  // As if three words had been learned as well as the sounds.
  await page.evaluate(() => {
    const p = JSON.parse(localStorage.getItem("lit-progress"));
    const [, card] = p.cards.find(([s]) => s.kind === "FindSound");
    for (const target of ["cat", "dog", "sun"])
      p.cards.push([{ kind: "ReadWord", target }, card]);
    localStorage.setItem("lit-progress", JSON.stringify(p));
  });
  await page.reload();
  await app.button("Stories").click();
  await app.button("The Big Red Bus").click();
  await page.locator('[data-page="1"]').waitFor();
  await app.button("Next").click();
  await page.locator('[data-page="2"]').waitFor();
  await app.button("Home").click();
  await expect(app.button("Play")).toBeVisible();
  await expect(app.button("Stories")).toBeVisible();
});

for (const title of [
  "Wiz in a Mug",
  "Wiz Can Not Nap",
  "The Bug on the Rug",
  "The Red Van",
  "The Duck and the Sock",
  "The Ship and the Fish",
])
  test(`${title} can be read to the end`, async ({ app, page }) => {
    await app.setUp();
    await app.grownUps(
      () => app.open("Stories"),
      () => page.getByLabel("Open every story now").check(),
    );
    await app.button("Stories").click();
    await app.button(title).click();
    for (let n = 1; n <= 6; n++) {
      await page.locator(`[data-page="${n}"]`).waitFor();
      await app.shot(`${title.replaceAll(" ", "")}-${n}`);
      await app.button("Next").click();
    }
    await page.getByRole("img", { name: "The end" }).waitFor();
  });
