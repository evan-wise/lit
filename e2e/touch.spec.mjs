// What small hands do by accident, and the little things that answer them.
import { TALL, expect, test } from "./app.mjs";

const heard = (page, clip) =>
  page.waitForResponse((r) => r.url().includes(`/${clip}.`));

test.describe("on a phone", () => {
  test.use({ viewport: TALL, hasTouch: true, isMobile: true });

  test("pinching never zooms", async ({ app, page }) => {
    await app.setUp();
    const cdp = await page.context().newCDPSession(page);
    // Two fingers moving apart. The browser's ready-made pinch zooms nothing here.
    const touch = (type, ...apart) =>
      cdp.send("Input.dispatchTouchEvent", {
        type,
        touchPoints: apart.flatMap((d) => [
          { x: 195, y: 420 - d, id: 0 },
          { x: 195, y: 420 + d, id: 1 },
        ]),
      });
    const zoom = async () => {
      await touch("touchStart", 30);
      for (let d = 40; d <= 200; d += 10) {
        await touch("touchMove", d);
        await page.waitForTimeout(16);
      }
      await touch("touchEnd");
      return page.evaluate(() => visualViewport.scale);
    };
    expect(await zoom(), "on the street").toBe(1);
    await app.button("Grown-ups").click();
    await app.type("2580");
    await app.button("Start here").first().waitFor();
    expect(await zoom(), "on the grown-ups' page").toBe(1);
    await app.button("Home").click();
    await app.button("Play").click();
    await page.locator("[data-kind]").waitFor();
    expect(await zoom(), "in a question").toBe(1);
  });
});

test("a double tap on Next does not answer the next question", async ({
  app,
  page,
}) => {
  await app.setUp();
  await app.grownUps(app.startAt("words"));
  await app.button("Play").click();
  for (let i = 0; i < 6; i++) {
    const { target } = await app.question();
    await page.locator("[data-kind] [data-choice], #draw").first().waitFor();
    // Answer it, without `answer`, which presses Next only once.
    const { kind } = await app.question();
    if (["DrawLetter", "SpellWord"].includes(kind)) {
      await app.answer("right");
      continue;
    }
    await page.locator(`[data-kind] [data-choice="${target}"]`).click();
    const next = await app.button("Next").boundingBox();
    await expect(app.button("Next")).toBeEnabled();
    await page.waitForTimeout(500);
    const [x, y] = [next.x + next.width / 2, next.y + next.height / 2];
    await page.mouse.dblclick(x, y, { delay: 20 });
    await page.waitForTimeout(700);
    expect((await app.progress()).history).toHaveLength(i + 1);
    await expect(page.locator(".cover.open, .answer")).toHaveCount(0);
  }
});

test("a lit window says its letter", async ({ app, page }) => {
  await app.setUp();
  await expect(app.button("Letter m"), "not learned yet").toHaveCount(0);
  await app.grownUps(app.startAt("sounds"));
  await app.shot("Home-lit");
  await Promise.all([
    heard(page, "sound_m"),
    app.button("Letter m").locator("visible=true").click(),
  ]);
});

test("little sounds are made, unless a grown-up asks for calm", async ({
  app,
  page,
}) => {
  await page.addInitScript(() => {
    window.notes = 0;
    const start = OscillatorNode.prototype.start;
    OscillatorNode.prototype.start = function (...when) {
      window.notes++;
      return start.apply(this, when);
    };
  });
  const notes = () => page.evaluate(() => window.notes);
  await app.setUp();
  const before = await notes();
  await app.button("Zara").click();
  expect(await notes()).toBeGreaterThan(before);

  await app.grownUps(
    () => app.open("Sounds and movement"),
    () => page.getByLabel("Keep things calm").check(),
  );
  const quiet = await notes();
  await app.button("Zara").click();
  await app.button("Play").click();
  await page.locator("[data-kind]").waitFor();
  expect(await notes()).toBe(quiet);
  expect((await app.progress()).calm).toBe(true);
});

test("teams of letters are met, and spelled as one tile", async ({
  app,
  page,
}) => {
  await app.setUp();
  await app.grownUps(app.startAt("teams"));
  // As if the sounds of the teams, and one word with them, were already known.
  await page.evaluate(() => {
    const p = JSON.parse(localStorage.getItem("lit-progress"));
    const [, card] = p.cards.find(([s]) => s.kind === "FindSound");
    for (const target of ["sh", "ch", "th"])
      p.cards.push([{ kind: "FindSound", target }, card]);
    for (const kind of ["BlendWord", "ReadWord"])
      p.cards.push([{ kind, target: "ship" }, card]);
    localStorage.setItem("lit-progress", JSON.stringify(p));
  });
  await page.reload();
  const met = new Set();
  for (let sitting = 0; met.size < 2; sitting++) {
    expect(sitting, [...met].join()).toBeLessThan(8);
    if (sitting) await app.grownUps(app.skipBreak);
    await app.button("Play").click();
    for (let i = 0; i < 10; i++) {
      const { kind, target } = await app.question();
      if (kind === "FindSound" && target === "ck") met.add("ck");
      if (kind === "SpellWord" && target === "ship") met.add("ship");
      if (kind === "SpellWord" && target === "ship")
        await app.shot("SpellTeam");
      await app.answer("right");
    }
  }
});
