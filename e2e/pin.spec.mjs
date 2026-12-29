// The PIN pad under hurried thumbs, with real touches: Playwright's own `click` is
// too neat to lose any.
import { expect, PIN, TALL, test } from "./app.mjs";

test.use({ viewport: TALL, hasTouch: true, isMobile: true });

/** Fingers, each `[id, x, y]`. `down` and `move` take all that are on the glass, and
 *  `up` those that leave it, or none for all. */
async function fingers(page) {
  const cdp = await page.context().newCDPSession(page);
  const send = (type, touchPoints) =>
    cdp.send("Input.dispatchTouchEvent", {
      type,
      touchPoints: touchPoints.map(([id, x, y]) => ({ id, x, y })),
    });
  return {
    down: (...on) => send("touchStart", on),
    move: (...on) => send("touchMove", on),
    up: (...gone) => send("touchEnd", gone),
  };
}

const middle = async (app, digit) => {
  const box = await app.button(digit).boundingBox();
  return [box.x + box.width / 2, box.y + box.height / 2];
};
const atGate = async (app) => {
  await app.setUp();
  await app.button("Grown-ups").click();
  await app.button("Delete").waitFor();
};
const opened = (page) => expect(page.getByRole("tab").first()).toBeVisible();

test("a PIN counts when each finger slides", async ({ app, page }) => {
  await atGate(app);
  const hand = await fingers(page);
  for (const [i, digit] of [...PIN].entries()) {
    const [x, y] = await middle(app, digit);
    const [dx, dy] = [
      [30, 8],
      [-26, 20],
      [4, 34],
      [28, -24],
    ][i];
    await hand.down([0, x, y]);
    await hand.move([0, x + dx / 2, y + dy / 2]);
    await hand.move([0, x + dx, y + dy]);
    await hand.up();
  }
  await opened(page);
});

test("a PIN counts when thumbs overlap", async ({ app, page }) => {
  await atGate(app);
  const hand = await fingers(page);
  const at = [];
  for (const digit of PIN) at.push(await middle(app, digit));
  // Each thumb lands before the one before it has lifted.
  await hand.down([0, ...at[0]]);
  for (let i = 1; i < 4; i++) {
    await hand.down([i - 1, ...at[i - 1]], [i, ...at[i]]);
    await hand.up([i - 1, ...at[i - 1]]);
  }
  await hand.up();
  await opened(page);
});

test("a PIN counts when keys are held or missed by a little", async ({
  app,
  page,
}) => {
  await atGate(app);
  const hand = await fingers(page);
  for (const [i, digit] of [...PIN].entries()) {
    const box = await app.button(digit).boundingBox();
    // On the line between two keys, or pressed for longer than a browser likes.
    const [x, y] =
      i % 2 ? [box.x + box.width / 2, box.y - 2] : await middle(app, digit);
    await hand.down([0, x, y]);
    await page.waitForTimeout(i % 2 ? 30 : 700);
    await hand.up();
  }
  await opened(page);
});
