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
  await app.shot("Shelf");
  await app.openStory("The Big Red Bus");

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
  await app.patchProgress((p) => {
    const [, card] = p.cards.find(([s]) => s.kind === "FindSound");
    for (const target of ["cat", "dog", "sun"])
      p.cards.push([{ kind: "ReadWord", target }, card]);
  });
  await app.button("Stories").click();
  await app.openStory("The Big Red Bus");
  await page.locator('[data-page="1"]').waitFor();
  await app.button("Next").click();
  await page.locator('[data-page="2"]').waitFor();
  await app.button("Home").click();
  await expect(app.button("Play")).toBeVisible();
  await expect(app.button("Stories")).toBeVisible();
});

for (const [title, pages] of [
  ["The Mat", 5],
  ["Wiz in a Tin", 5],
  ["The Fan", 5],
  ["Wiz Has a Map", 6],
  ["Wiz on Top", 6],
  ["Wiz Can Dig", 6],
  ["The Hat on the Log", 6],
  ["Wiz in a Mug", 6],
  ["Wiz Can Not Nap", 6],
  ["The Bug on the Rug", 6],
  ["The Red Van", 6],
  ["The Duck and the Sock", 6],
  ["The Ship and the Fish", 6],
  ["Wiz in the Hat Shop", 6],
  ["Wiz and the Moth", 6],
])
  test(`${title} can be read to the end`, async ({ app, page }) => {
    await app.setUp();
    await app.grownUps(
      () => app.open("Stories"),
      () => page.getByLabel("Open every story now").check(),
    );
    await app.button("Stories").click();
    await app.openStory(title);
    for (let n = 1; n <= pages; n++) {
      await page.locator(`[data-page="${n}"]`).waitFor();
      await app.shot(`${title.replaceAll(" ", "")}-${n}`);
      await app.button("Next").click();
    }
    await page.getByRole("img", { name: "The end" }).waitFor();
  });
