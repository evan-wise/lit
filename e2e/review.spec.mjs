// Checking the built-in voice: a page for whoever makes Lit.
import { CLIPS, expect, test } from "./app.mjs";

const VOICE = "Wiz's voice";
const CHECK = "Check the built-in voice";
const shown = (page, text) =>
  page
    .locator(".words")
    .getByRole("img", { name: text, exact: true })
    .waitFor();

test("families never see the page for checking the voice", async ({ app }) => {
  await app.setUp();
  await app.grownUps(async () => {
    await app.open(VOICE);
    await app.button("Record your voice").waitFor();
    await expect(app.button(CHECK)).toHaveCount(0);
  });
});

test("a developer hears each clip and notes what is wrong", async ({
  app,
  page,
  context,
}) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await app.setUp();
  await page.goto("./#developer");
  await page.reload();
  const notes = () => app.stored("lit-voice-notes");
  const open = async () => {
    await app.open(VOICE);
    await app.button(CHECK).click();
  };
  await app.grownUps(async () => {
    await open();
    // Letter sounds come first. Each is heard as it comes up.
    await shown(page, "a");
    await app.button("Sounds good").click();
    await shown(page, "b");
    await app.button("Too short").click();
    await app.button("Cut off").click();
    await app.button("Cut off").click();
    await page.getByLabel("Anything else").fill("like d");
    await app.shot("Review");
    await app.button("Save problem").click();

    // The next starts with nothing noted, and what was noted can be changed.
    await shown(page, "c");
    await app.button("Sounds good").waitFor();
    await expect(page.getByText(`2 of ${CLIPS} checked`)).toBeVisible();
    await app.button("Copy the 1 with problems").click();
    await expect(page.getByText("Copied.")).toBeVisible();
    expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(
      "sound_b: Too short, like d",
    );
    await app.button("All clips").click();
    await app.button("b checked").click();
    await expect(app.button("Too short")).toHaveAttribute(
      "aria-pressed",
      "true",
    );
    await app.button("Back to the grown-ups' page").click();
  });
  const saved = await notes();
  expect(Object.keys(saved)).toEqual(["sound_a", "sound_b"]);

  // A clip made again has to be checked again.
  saved.sound_a.mark = "another";
  await page.evaluate(
    (s) => localStorage.setItem("lit-voice-notes", s),
    JSON.stringify(saved),
  );
  await page.reload();
  await app.grownUps(async () => {
    await open();
    await shown(page, "a");
    await expect(page.getByText(`1 of ${CLIPS} checked`)).toBeVisible();
    await app.button("Back to the grown-ups' page").click();
  });
});
