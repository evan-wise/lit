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

test.describe("small hands", () => {
  test.use({ viewport: TALL, hasTouch: true, isMobile: true });

  /** Fingers, by hand: the browser decides for itself what counts as a click. */
  async function fingers(page) {
    const cdp = await page.context().newCDPSession(page);
    return (type, ...points) =>
      cdp.send("Input.dispatchTouchEvent", {
        type,
        touchPoints: points.map(([x, y, id = 0]) => ({ x, y, id })),
      });
  }
  const middle = async (thing) => {
    const box = await thing.boundingBox();
    return [box.x + box.width / 2, box.y + box.height / 2];
  };
  /** Counts the presses that reach the app. */
  const count = (page) =>
    page.evaluate(() => {
      window.pressed = [];
      document.querySelector("#main").addEventListener("click", (e) => {
        window.pressed.push(e.target.closest("button, .tap")?.ariaLabel);
      });
    });
  const pressed = (page) => page.evaluate(() => window.pressed);

  test("a press counts if it is light, slides, rests or has company", async ({
    app,
    page,
  }) => {
    await app.setUp();
    await count(page);
    const touch = await fingers(page);
    const zara = app.button("Zara");
    const [x, y] = await middle(zara);

    await touch("touchStart", [x, y]);
    await touch("touchEnd");
    expect(await pressed(page), "a quick tap, once only").toEqual(["Zara"]);

    await touch("touchStart", [x - 20, y]);
    for (let d = -20; d <= 25; d += 5) await touch("touchMove", [x + d, y]);
    await touch("touchEnd");
    expect(await pressed(page), "a slide").toHaveLength(2);

    await touch("touchStart", [x, y]);
    await page.waitForTimeout(1200);
    await touch("touchEnd");
    expect(await pressed(page), "a long rest").toHaveLength(3);

    // The other hand holds the phone by the sky.
    const thumb = [380, 300, 1];
    await touch("touchStart", thumb);
    await touch("touchStart", thumb, [x, y, 2]);
    await touch("touchEnd", thumb);
    await touch("touchEnd");
    expect(await pressed(page), "a thumb on the edge").toHaveLength(4);

    const box = await zara.boundingBox();
    await touch("touchStart", [x, box.y - 12]);
    await touch("touchEnd");
    expect(await pressed(page), "a near miss").toEqual(Array(5).fill("Zara"));

    await touch("touchStart", [x, y]);
    await touch("touchMove", [x + 40, y - 300]);
    await touch("touchEnd");
    expect(await pressed(page), "dragged well away").toHaveLength(5);
  });

  test("two fingers on two answers count as one", async ({ app, page }) => {
    await app.setUp();
    await app.onlyAsk("FindSound", { level: 1, daysAgo: 1 });
    await app.button("Play").click();
    const { target } = await app.question();
    const wrong = page.locator(
      `[data-kind] [data-choice]:not([data-choice="${target}"])`,
    );
    const [a, b] = [await middle(wrong.first()), await middle(wrong.last())];
    await page.waitForTimeout(500);
    const touch = await fingers(page);
    await touch("touchStart", [...a, 1]);
    await touch("touchStart", [...a, 1], [...b, 2]);
    await touch("touchEnd", [...b, 2]);
    await touch("touchEnd");
    await expect(page.locator(".cover.open")).toHaveCount(1);
    await expect(app.button("Next"), "one slip is forgiven").toHaveCount(0);
    // A cover that is already open does not count again.
    const open = page.locator(".cover.open");
    await expect(open).toBeDisabled();
    await touch("touchStart", await middle(open));
    await touch("touchEnd");
    await expect(app.button("Next")).toHaveCount(0);
  });

  test("a press never lands on the next screen as well", async ({
    app,
    page,
  }) => {
    await app.setUp();
    const touch = await fingers(page);
    await touch("touchStart", await middle(app.button("Grown-ups")));
    await touch("touchEnd");
    await page.getByRole("status", { name: /of 4 numbers/ }).waitFor();
    await page.waitForTimeout(400);
    await expect(
      page.getByRole("status", { name: "0 of 4 numbers" }),
    ).toBeVisible();
  });
});

test("things to press sink, spring back, and wiggle now and then", async ({
  app,
  page,
}) => {
  // Every movement that `press.js` makes, and what it was given to.
  await page.addInitScript(() => {
    window.moves = [];
    const animate = Element.prototype.animate;
    Element.prototype.animate = function (frames, how) {
      const what = JSON.stringify(frames).match(/scale|rotate/)?.[0];
      const on = this.closest("button, .tap")?.ariaLabel;
      window.moves.push({ what, on });
      return animate.call(this, frames, how);
    };
  });
  const moves = (what) =>
    page.evaluate((w) => window.moves.filter((m) => m.what === w), what);
  await app.setUp();
  await page.evaluate(() => {
    window.moves = [];
  });
  await app.button("Zara").click();
  expect((await moves("scale")).map((m) => m.on)).toEqual([
    "Zara",
    undefined, // The ring under the finger.
    "Zara",
  ]);
  await expect.poll(() => moves("rotate"), { timeout: 9000 }).toHaveLength(1);
  expect((await moves("rotate"))[0].on, "the way in comes first").toBe("Play");

  // But not once a grown-up has asked for calm.
  await app.patchProgress((p) => {
    p.calm = true;
  });
  await page.waitForTimeout(7000);
  expect(await moves("rotate")).toEqual([]);
  await app.patchProgress((p) => {
    p.calm = false;
  });

  // Answers wiggle together, so that none looks like the right one.
  await app.onlyAsk("FindSound", { level: 1, daysAgo: 1 });
  await app.button("Play").click();
  const answers = page.locator("[data-kind] [data-choice]");
  await answers.first().waitFor();
  const all = await answers.evaluateAll((els) => els.map((e) => e.ariaLabel));
  await page.evaluate(() => {
    window.moves = [];
  });
  const wiggled = async () => (await moves("rotate")).map((m) => m.on);
  await expect
    .poll(wiggled, { timeout: 22_000 })
    .toEqual(expect.arrayContaining(all));
  expect(all.length).toBeGreaterThan(1);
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

test("teams of letters are met, and spelled as one tile", async ({ app }) => {
  await app.setUp();
  await app.grownUps(app.startAt("teams"));
  // As if the sounds of the teams, and one word with them, were already known.
  await app.patchProgress((p) => {
    const [, card] = p.cards.find(([s]) => s.kind === "FindSound");
    for (const target of ["sh", "ch", "th"])
      p.cards.push([{ kind: "FindSound", target }, card]);
    for (const kind of ["BlendWord", "ReadWord"])
      p.cards.push([{ kind, target: "ship" }, card]);
  });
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
