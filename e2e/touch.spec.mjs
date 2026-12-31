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
    await app.open("Progress");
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
    await app.ready();
    const touch = await fingers(page);
    const zara = app.button("Zara");
    const [x, y] = await middle(zara);

    await touch("touchStart", [x, y]);
    await touch("touchEnd");
    expect(await pressed(page), "a quick tap, once only").toEqual(["Zara"]);

    await app.ready();
    await touch("touchStart", [x - 20, y]);
    for (let d = -20; d <= 25; d += 5) await touch("touchMove", [x + d, y]);
    await touch("touchEnd");
    expect(await pressed(page), "a slide").toHaveLength(2);

    await app.ready();
    await touch("touchStart", [x, y]);
    await page.waitForTimeout(1200);
    await touch("touchEnd");
    expect(await pressed(page), "a long rest").toHaveLength(3);

    await app.ready();
    // The other hand holds the phone by the sky.
    const thumb = [380, 300, 1];
    await touch("touchStart", thumb);
    await touch("touchStart", thumb, [x, y, 2]);
    await touch("touchEnd", thumb);
    await touch("touchEnd");
    expect(await pressed(page), "a thumb on the edge").toHaveLength(4);

    await app.ready();
    const box = await zara.boundingBox();
    await touch("touchStart", [x, box.y - 12]);
    await touch("touchEnd");
    expect(await pressed(page), "a near miss").toEqual(Array(5).fill("Zara"));

    await app.ready();
    await touch("touchStart", [x, y]);
    await touch("touchMove", [x + 40, y - 300]);
    await touch("touchEnd");
    expect(await pressed(page), "dragged well away").toHaveLength(5);
  });

  test("a hand resting on the way out or on the paper does nothing", async ({
    app,
    page,
  }) => {
    await app.setUp();
    await app.onlyAsk("DrawLetter", { level: 1, daysAgo: 1 });
    await app.button("Play").click();
    await page.locator("#draw").waitFor();
    await app.ready();
    const touch = await fingers(page);
    const home = await middle(app.button("Home"));
    await touch("touchStart", home);
    await page.waitForTimeout(900);
    await touch("touchEnd");
    await expect(page.locator("#draw"), "still drawing").toBeVisible();

    const cdp = await page.context().newCDPSession(page);
    const [x, y] = await middle(page.locator("#draw"));
    for (const [radius, lines] of [
      [60, 0],
      [12, 1],
    ]) {
      const at = { x, y, radiusX: radius, radiusY: radius };
      for (const [type, touchPoints] of [
        ["touchStart", [at]],
        ["touchMove", [{ ...at, y: y + 40 }]],
        ["touchEnd", []],
      ])
        await cdp.send("Input.dispatchTouchEvent", { type, touchPoints });
      await expect(page.locator("#draw .ink")).toHaveCount(lines);
    }

    await touch("touchStart", home);
    await touch("touchEnd");
    await expect(app.button("Play"), "a tap still leaves").toBeVisible();
  });

  test("two fingers on two answers count as one", async ({ app, page }) => {
    await app.setUp();
    await app.onlyAsk("FindSound", { level: 1, daysAgo: 1 });
    await app.button("Play").click();
    const { target } = await app.question();
    const wrong = page.locator(
      `[data-kind] [data-choice]:not([data-choice="${target}"])`,
    );
    // Not before the blocks have landed, or the fingers would aim at thin air.
    await app.ready();
    const [a, b] = [await middle(wrong.first()), await middle(wrong.last())];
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

  test("a run of taps never gets past the answer unseen", async ({
    app,
    page,
  }) => {
    await app.setUp();
    await app.onlyAsk("FindSound", { level: 1, daysAgo: 1 });
    await app.button("Play").click();
    const { target } = await app.question();
    await page.locator(`[data-choice="${target}"]`).waitFor();
    await app.ready();
    const touch = await fingers(page);
    const tap = async (at) => {
      await touch("touchStart", at);
      await touch("touchEnd");
      await page.waitForTimeout(90);
    };
    // Where "Next" will be, on a screen this tall.
    const next = [TALL.width / 2, TALL.height - 40];
    await tap(await middle(page.locator(`[data-choice="${target}"]`)));
    const until = Date.now() + 1500;
    while (Date.now() < until) await tap(next);
    await expect(app.button("Next"), "still on the answer").toBeVisible();
    expect((await app.progress()).history, "not yet counted").toHaveLength(0);
    // And it gives in to somebody who means it.
    await app.ready();
    await tap(next);
    await expect
      .poll(async () => (await app.progress()).history.length)
      .toBe(1);
  });

  test("a press never lands on the next screen as well", async ({
    app,
    page,
  }) => {
    await app.setUp();
    await app.ready();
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

/** Notes every movement that scripts make, and what it was given to. */
const watchMoves = (page) =>
  page.addInitScript(() => {
    window.moves = [];
    const animate = Element.prototype.animate;
    Element.prototype.animate = function (frames, how) {
      const what = JSON.stringify(frames).match(/scale|rotate/)?.[0];
      const on = this.closest("button, .tap")?.ariaLabel;
      window.moves.push({ what, on });
      return animate.call(this, frames, how);
    };
  });
/** What has moved this way since this was last asked. */
const moved = (page, way) =>
  page.evaluate(
    (way) =>
      window.moves
        .splice(0)
        .filter((m) => m.what === way)
        .map((m) => m.on),
    way,
  );

test("things to press sink and spring back", async ({ app, page }) => {
  await watchMoves(page);
  await app.setUp();
  await app.button("Zara").click();
  // Her hands move along with her. In between is the ring under the finger.
  const twice = ["Zara", "Zara"];
  expect(await moved(page, "scale")).toEqual([...twice, undefined, ...twice]);
});

test("things to press wiggle now and then, unless all is calm", async ({
  app,
  page,
}) => {
  await page.clock.install();
  await watchMoves(page);
  await app.setUp();
  await page.clock.runFor("02:00");
  const seen = await moved(page, "rotate");
  expect(seen.length).toBeGreaterThan(15);
  expect(seen.length).toBeLessThan(36);
  seen.forEach((on, i) => {
    if (i % 2 === 0) expect(on, "the way in comes up most").toBe("Play");
    else
      expect([
        "Zara",
        "Wiz",
        "Choose a colour",
        "Cloud",
        "cat",
        "sun",
      ]).toContain(on);
  });

  await app.patchProgress((p) => {
    p.calm = true;
  });
  await app.button("Play").waitFor();
  await page.clock.runFor("01:00");
  expect(await moved(page, "rotate")).toEqual([]);
});

test("answers wiggle together, and ways out not at all", async ({
  app,
  page,
}) => {
  await page.clock.install();
  await watchMoves(page);
  await app.setUp();
  await app.onlyAsk("FindSound", { level: 1, daysAgo: 1 });
  await app.button("Play").click();
  const answers = page.locator("[data-kind] [data-choice]");
  await answers.first().waitFor();
  const all = await answers.evaluateAll((els) => els.map((e) => e.ariaLabel));
  await moved(page, "rotate");
  await page.clock.runFor("01:00");
  const seen = (await moved(page, "rotate")).join(" ");
  expect(seen).toContain(all.join(" "));
  const rest = seen.replaceAll(all.join(" "), "").trim();
  expect(rest, "nothing else but Wiz").toMatch(/^(Hear it again\s*)*$/);

  await app.button("Home").click();
  await app.onlyAsk("SayWord", { level: 1, daysAgo: 1 });
  await app.button("Play").click();
  await app.button("Yes").waitFor();
  await moved(page, "rotate");
  await page.clock.runFor("01:00");
  expect(new Set(await moved(page, "rotate"))).toEqual(
    new Set(["Hear it again", "Hear the sounds"]),
  );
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
    await app.ready();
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
  // Every letter is known, so home has moved on. The street is still there to visit.
  await app.button("Another place").click();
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

test("the street answers a poke, and nothing starts", async ({ app, page }) => {
  await app.setUp();
  for (const [thing, clip] of [
    ["cat", "word_cat"],
    ["sun", "word_sun"],
  ]) {
    const said = heard(page, clip);
    await app.ready();
    // They never keep quite still, which `click` would wait for.
    await app.button(thing).click({ force: true });
    await said;
  }
  // However fast they come.
  await page.evaluate(() => {
    window.pokes = 0;
    document.querySelector("#main").addEventListener("click", (e) => {
      if (e.target.closest('[aria-label="cat"]')) window.pokes++;
    });
  });
  const box = await app.button("cat").boundingBox();
  for (let i = 0; i < 4; i++) {
    await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
    await page.waitForTimeout(90);
  }
  expect(await page.evaluate(() => window.pokes)).toBe(4);
  await app.button("Cloud").first().click({ force: true });
  await expect(page.locator(".drip:visible").first()).toBeAttached();
  await app.button("Dark window").first().click();
  await expect(page.locator(".peep")).toHaveCount(1);
  await expect(app.button("Play")).toBeVisible();
  expect((await app.progress()).history).toEqual([]);
});

test("words and pictures can be heard again, as often as wanted", async ({
  app,
  page,
}) => {
  await app.setUp();
  await app.onlyAsk("SpellWord", { level: 1, daysAgo: 1 });
  await app.button("Play").click();
  const { target } = await app.question();
  const slow = heard(page, `slow_${target}`);
  await app.button(`Hear ${target}`).click();
  await slow;
  const tiles = target.match(/sh|ch|th|ck|./g);
  await page.locator(`[data-choice="${tiles[0]}"]`).click();
  await app.button(`Hear ${tiles[0]}`).click();
  for (const t of tiles.slice(1))
    await page.locator(`[data-choice="${t}"]`).click();
  // On the answer, the word and its picture each say themselves and stay put.
  await app.button("Next").waitFor();
  for (let i = 0; i < 2; i++) {
    await app.button(`Hear ${target}`).click();
    await app.button(target).click();
  }
  await expect(app.button("Next")).toBeVisible();
  expect((await app.progress()).history).toHaveLength(0);
});
