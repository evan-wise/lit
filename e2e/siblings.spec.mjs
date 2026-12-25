// Brothers and sisters: adding one, taking turns, and keeping everyone's things
// apart. What was saved when Lit knew only one child must survive.
import { expect, PIN, test } from "./app.mjs";

const look = (hair, skin) => ({
  skin,
  hair,
  hair_colour: 3,
  clothes: 1,
  glasses: false,
  beard: false,
});
const GROWN_UPS = [{ role: "Mom", look: look("Long", 2) }];
/** As saved before there could be more than one child. */
const OLD_FAMILY = {
  name: "Ada",
  child: look("Bunches", 4),
  grown_ups: GROWN_UPS,
  pin: PIN,
};
const PINK = "#ff7ab8";
const BLUE = "#2a6bff";

const saved = (page) =>
  page.evaluate(() =>
    Object.fromEntries(
      Object.entries(localStorage).filter(([k]) =>
        /^lit-(prog|col|fam)/.test(k),
      ),
    ),
  );
const answers = async (page, key = "lit-progress") =>
  JSON.parse((await saved(page))[key] ?? "null")?.history.length;
const favourite = (page) =>
  page.locator(".app").evaluate((e) => e.style.getPropertyValue("--p0").trim());

/** Starts the app with something already saved. Only the first page load gets it. */
async function start(app, entries) {
  const { page } = app;
  await page.goto("/");
  await page.evaluate((entries) => {
    localStorage.clear();
    for (const [k, v] of Object.entries(entries))
      localStorage.setItem(k, typeof v === "string" ? v : JSON.stringify(v));
  }, entries);
  await page.reload();
}
const withAda = (app) =>
  start(app, { "lit-family": OLD_FAMILY, "lit-colour": PINK });

/** To the grown-ups' page, to stay there for a while. */
async function visit(app) {
  await app.button("Grown-ups").click();
  await app.type(PIN);
}
/** Adds a child from the grown-ups' page, and stays there. */
async function add(app, name) {
  const { page } = app;
  await app.open("Your family");
  await app.button("Add a brother or sister").click();
  await page.getByLabel("First name").fill(name);
  await app.button("Next").click();
  await app.button("Next").click();
  await expect(whose(page, name)).toHaveAttribute("aria-pressed", "true");
}
const whose = (page, name) =>
  page
    .getByRole("group", { name: "Whose page" })
    .getByRole("button", { name, exact: true });
async function choose(app, colour) {
  await app.button(colour).click();
  await app.button("Done").click();
  await app.button("Play").waitFor();
}
/** Answers the first question, which is always a new letter, and goes home. `key` is
 *  where the answer should be saved. */
async function answer(app, key) {
  const { page } = app;
  const before = (await answers(page, key)) ?? 0;
  await app.button("Play").click();
  const play = page.locator("[data-kind]");
  await play.waitFor();
  await app.button("Next").click();
  await play
    .locator(`[data-choice="${await play.getAttribute("data-target")}"]`)
    .click();
  await app.button("Next").click();
  await expect.poll(() => answers(page, key)).toBe(before + 1);
  await app.button("Home").click();
}
/** Everybody shows and can be pressed, whichever way round the screen is, and the
 *  one playing is the biggest, and named. */
async function everyoneIsThere(app, playing, waiting, door) {
  const { page } = app;
  for (const [width, height] of [
    [360, 740],
    [740, 360],
    [768, 1024],
    [1024, 768],
  ]) {
    await page.setViewportSize({ width, height });
    await expect(turn(page)).toHaveAccessibleName(playing);
    await expect(
      page.locator(".whose-turn").getByRole("img", { name: playing }),
    ).toBeInViewport({ ratio: 1 });
    const front = await turn(page).locator(".person").boundingBox();
    await expect(page.locator(".waiting")).toHaveCount(waiting.length);
    for (const name of waiting) {
      await expect(app.button(name)).toBeInViewport({ ratio: 0.95 });
      await app.button(name).click({ trial: true });
      expect((await app.button(name).boundingBox()).width).toBeLessThan(
        front.width,
      );
    }
    for (const name of ["Grown-ups", door])
      await app.button(name).click({ trial: true });
  }
}
/** A grown-up's recordings belong to the whole family. */
const recordings = (page, add) =>
  page.evaluate(
    (add) =>
      new Promise((done, fail) => {
        const opening = indexedDB.open("lit-voice", 1);
        opening.onupgradeneeded = () =>
          opening.result.createObjectStore("takes");
        opening.onerror = () => fail(opening.error);
        opening.onsuccess = () => {
          const db = opening.result;
          const takes = db
            .transaction("takes", "readwrite")
            .objectStore("takes");
          if (add) takes.put(new Blob(["sound"], { type: "audio/wav" }), add);
          const keys = takes.getAllKeys();
          keys.onsuccess = () => {
            db.close();
            done(keys.result);
          };
        };
      }),
    add,
  );
/** The child whose turn it is stands in front, with their name. */
const turn = (page) => page.locator(".child-tag");

test("one child sees no sign of brothers or sisters", async ({ app, page }) => {
  await withAda(app);
  await expect(turn(page)).toHaveAccessibleName("Ada");
  await expect(page.locator(".waiting")).toHaveCount(0);
  await visit(app);
  await expect(page.getByRole("group", { name: "Whose page" })).toHaveCount(0);
  await app.open("Your family");
  await expect(page.getByRole("button", { name: /^Remove/ })).toHaveCount(0);
  await app.open("Time limits");
  await expect(app.button("Erase all progress")).toBeVisible();
});

test("what was saved for one child stays theirs", async ({ app, page }) => {
  await withAda(app);
  await answer(app);
  // Exactly what an older version left: the old family, with today's answers.
  // Some answers date from when Wiz could listen.
  const before = await saved(page);
  before["lit-progress"] = before["lit-progress"]
    .replace('"listener":"GrownUp"', '"listener":"Wiz"')
    .replace('"outcome":"Unaided"', '"outcome":"Tried"');
  expect(before["lit-progress"]).toMatch(/"Wiz".*"Tried"/);
  await start(app, { ...before, "lit-family": OLD_FAMILY, "lit-colour": BLUE });
  await expect(turn(page)).toHaveAccessibleName("Ada");
  expect(await favourite(page)).toBe(BLUE);
  expect((await saved(page))["lit-progress"]).toBe(before["lit-progress"]);

  await visit(app);
  await expect(page.getByText(/^1 answers so far/)).toBeVisible();
  await add(app, "Bo");
  const after = await saved(page);
  expect(after["lit-progress"]).toBe(before["lit-progress"]);
  expect(after["lit-colour"]).toBe(BLUE);
  const family = JSON.parse(after["lit-family"]);
  expect(family.children[0]).toEqual({
    id: 0,
    name: "Ada",
    look: OLD_FAMILY.child,
  });
  expect([family.pin, family.grown_ups]).toEqual([PIN, GROWN_UPS]);
});

test("thinking better of adding a child changes nothing", async ({
  app,
  page,
}) => {
  await withAda(app);
  await answer(app);
  const before = await saved(page);
  await visit(app);
  await app.open("Your family");
  await app.button("Add a brother or sister").click();
  await expect(app.button("Next")).toHaveCount(0);
  await page.getByLabel("First name").fill("Bo");
  await app.button("Back").click();
  await app.button("Home").click();
  await expect(turn(page)).toHaveAccessibleName("Ada");
  expect(await saved(page)).toEqual(before);
});

test("children take turns, each with their own colour and progress", async ({
  app,
  page,
}) => {
  await withAda(app);
  await answer(app);
  await visit(app);
  await add(app, "Bo");
  await expect(page.getByText("This is Bo's progress.")).toBeVisible();
  await expect(page.getByText(/^0 answers so far/)).toBeVisible();
  await app.button("Home").click();

  // A new child picks a colour first, unless somebody else wants to play.
  await app.button("Home").click();
  await expect(turn(page)).toHaveAccessibleName("Ada");
  await page.locator(".waiting").click();
  await choose(app, "blue");
  await expect(turn(page)).toHaveAccessibleName("Bo");
  expect(await favourite(page)).toBe(BLUE);
  await answer(app, "lit-progress-1");
  const bo = (await saved(page))["lit-progress-1"];
  expect(JSON.parse(bo).history[0].skill.target).toBe("b"); // Their own initial.

  await page.reload();
  if (await app.button("Home").count()) await app.button("Home").click();
  await expect(turn(page)).toHaveAccessibleName("Bo"); // Remembered.
  await app.button("Ada").click();
  await expect(turn(page)).toHaveAccessibleName("Ada");
  expect(await favourite(page)).toBe(PINK);
  expect(await answers(page)).toBe(1);
  expect((await saved(page))["lit-progress-1"]).toBe(bo);
  await page.reload();
  await expect(turn(page)).toHaveAccessibleName("Ada");
});

test("switching fast never mixes children up", async ({ app, page }) => {
  await withAda(app);
  await answer(app);
  await visit(app);
  await add(app, "Bo");
  await app.button("Home").click();
  await choose(app, "blue");
  const before = await saved(page);
  for (let i = 0; i < 12; i++) await page.locator(".waiting").click();
  await page.locator(".waiting").dblclick();
  // By keyboard too.
  await app.button("Ada").focus();
  await page.keyboard.press("Enter");
  await expect(turn(page)).toHaveAccessibleName("Ada");
  // Changing child on the way in through the door is too late.
  await app.button("Play").click();
  await page.locator(".waiting").dispatchEvent("click");
  await page.locator("[data-kind]").waitFor();
  await page.reload();
  const after = await saved(page);
  for (const k of [
    "lit-progress",
    "lit-colour",
    "lit-progress-1",
    "lit-colour-1",
  ])
    expect(after[k], k).toBe(before[k]);
  await expect(turn(page)).toHaveAccessibleName("Ada");
});

test("everyone is always on the street, even resting and at night", async ({
  app,
  page,
}) => {
  await withAda(app);
  await answer(app);
  await visit(app);
  await add(app, "Bo");
  await app.button("Home").click();
  await choose(app, "blue");
  await answer(app, "lit-progress-1");
  await everyoneIsThere(app, "Bo", ["Ada"], "Play");
  for (const [today, note] of [
    [{ rest_until: 4e9 }, /^Resting/],
    [{ sessions: 3 }, "All done for today."],
  ]) {
    await page.evaluate((today) => {
      const p = JSON.parse(localStorage.getItem("lit-progress-1"));
      p.today = { ...p.today, rest_until: 0, sessions: 0, ...today };
      localStorage.setItem("lit-progress-1", JSON.stringify(p));
    }, today);
    await page.reload();
    await expect(page.getByText(note)).toBeVisible();
    await everyoneIsThere(app, "Bo", ["Ada"], "Closed");
  }
});

test("the limits of the day are each child's own", async ({ app, page }) => {
  await withAda(app);
  await answer(app);
  await page.evaluate(() => {
    const p = JSON.parse(localStorage.getItem("lit-progress"));
    p.today.sessions = 3;
    localStorage.setItem("lit-progress", JSON.stringify(p));
  });
  await page.reload();
  await expect(page.getByText("All done for today")).toBeVisible();
  await visit(app);
  await add(app, "Bo");
  await app.button("Home").click();
  await choose(app, "blue");
  await app.button("Ada").click();
  await expect(page.getByText("All done for today")).toBeVisible();
  await app.button("Bo").click();
  await expect(app.button("Play")).toBeVisible();
});

test("a grown-up changes, erases and removes one child only", async ({
  app,
  page,
}) => {
  await withAda(app);
  await answer(app);
  await visit(app);
  await add(app, "Bo");
  await add(app, "Cy");
  const { "lit-progress": ada } = await saved(page);
  await recordings(page, "say_hello");

  // Asking about one child is not a yes for another.
  await app.open("Time limits");
  await app.button("Erase all of Cy's progress").click();
  await whose(page, "Ada").click();
  await expect(page.getByRole("button", { name: /^Yes, erase/ })).toHaveCount(
    0,
  );
  await whose(page, "Bo").click();
  await app.button("Erase all of Bo's progress").click();
  await app.button("Yes, erase everything Bo has learned").click();
  expect((await saved(page))["lit-progress"]).toBe(ada);

  await app.open("Your family");
  await app.button("Change Bo's name or picture").click();
  await page.getByLabel("First name").fill("Bea");
  await app.button("Next").click();
  await app.button("Next").click();
  await expect(whose(page, "Bea")).toBeVisible();

  await app.open("Your family");
  await app.button("Remove Bea from Lit").click();
  await app.button("No, keep Bea").click();
  await app.button("Remove Bea from Lit").click();
  await app.button("Yes, remove Bea and everything they have learned").click();
  await expect(whose(page, "Bea")).toHaveCount(0);
  await expect(whose(page, "Ada")).toHaveAttribute("aria-pressed", "true");
  const after = await saved(page);
  expect(after["lit-progress"]).toBe(ada);
  expect(Object.keys(after).filter((k) => k.endsWith("-1"))).toEqual([]);
  expect(await recordings(page)).toEqual(["say_hello"]);

  // A new child never inherits from one who was removed.
  await app.open("Your family");
  await add(app, "Di");
  expect(Object.keys(await saved(page))).toContain("lit-progress-3");
  // The first child can go as well, but not the last.
  for (const name of ["Ada", "Cy"]) {
    await whose(page, name).click();
    await app.open("Your family");
    await app.button(`Remove ${name} from Lit`).click();
    await app
      .button(`Yes, remove ${name} and everything they have learned`)
      .click();
  }
  await expect(page.getByRole("button", { name: /^Remove/ })).toHaveCount(0);
  await page.reload();
  await app.button("blue").click();
  await app.button("Done").click();
  await expect(turn(page)).toHaveAccessibleName("Di");
});

test("a full street has no room for more", async ({ app, page }) => {
  await withAda(app);
  await visit(app);
  for (const name of ["Bo", "Cy", "Di", "Eve"]) await add(app, name);
  await app.open("Your family");
  await expect(app.button("Add a brother or sister")).toHaveCount(0);
  await app.button("Home").click();
  await choose(app, "blue");
  await everyoneIsThere(app, "Eve", ["Ada", "Bo", "Cy", "Di"], "Play");
});
