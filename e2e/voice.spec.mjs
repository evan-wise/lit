// Recording the app's voice. The browser's pretend microphone beeps once a second.
import { expect, test } from "@playwright/test";

test.use({
  permissions: ["microphone"],
  launchOptions: { args: ["--use-fake-device-for-media-stream", "--use-fake-ui-for-media-stream"] },
});

const PIN = "2580";
const button = (page, name) => page.getByRole("button", { name, exact: true });

/** Sets the app up, and notes whose voice is heard: "mine" or "built-in". */
async function start(page) {
  await page.addInitScript(() => {
    window.heard = [];
    const kinds = new Map();
    const create = URL.createObjectURL;
    URL.createObjectURL = (blob) => {
      const url = create.call(URL, blob);
      kinds.set(url, blob.type === "audio/wav" ? "mine" : "built-in");
      return url;
    };
    const play = HTMLMediaElement.prototype.play;
    HTMLMediaElement.prototype.play = function () {
      window.heard.push(kinds.get(this.src));
      return play.call(this);
    };
  });
  await page.goto("/");
  await button(page, "Mom and Dad").click();
  await button(page, "Next").click();
  for (const digit of PIN + PIN) await button(page, digit).click();
  await page.getByLabel("First name").fill("Zara");
  await button(page, "Next").click();
  await button(page, "Next").click();
  await button(page, "blue").click();
  await button(page, "Done").click();
}

async function openVoice(page) {
  await button(page, "Grown-ups").click();
  await page.keyboard.type(PIN);
  await page.locator("summary", { has: page.getByRole("img", { name: "Wiz's voice" }) }).click();
}

const loudness = (page) => page.locator(".level").evaluate((e) => Number(e.style.getPropertyValue("--loud")));
async function recordOne(page) {
  await button(page, "Record").click();
  await button(page, "Stop").waitFor();
  await expect.poll(() => loudness(page)).toBeGreaterThan(0.1);
  await button(page, "Stop").click();
  await button(page, "Keep").waitFor();
}

/** Opens the palette, which says "Which color do you like best?". */
async function voiceOfPalette(page) {
  await page.evaluate(() => (window.heard = []));
  await button(page, "Choose a colour").click();
  await expect.poll(() => page.evaluate(() => window.heard.length)).toBe(1);
  const [whose] = await page.evaluate(() => window.heard);
  await button(page, "Done").click();
  return whose;
}

test("a recording takes the place of the built-in clip until it is removed", async ({ page }) => {
  await start(page);
  expect(await voiceOfPalette(page)).toBe("built-in");
  await openVoice(page);
  await button(page, "Record your voice").click();

  // Keeping a clip moves on to the next one, and shows how far along we are.
  const shown = (text) => page.locator(".words").getByRole("img", { name: text, exact: true });
  await shown("Hello! I'm Wiz.").waitFor();
  await recordOne(page);
  await button(page, "Again").click();
  await button(page, "Stop").waitFor();
  await expect.poll(() => loudness(page)).toBeGreaterThan(0.1);
  await button(page, "Stop").click();
  await button(page, "Keep").click();
  await shown("Which color do you like best?").waitFor();
  await expect(page.getByText("1 of 220 recorded")).toBeVisible();

  // With a keyboard, the one main button does it all.
  await page.keyboard.press("Space");
  await button(page, "Stop").waitFor();
  await expect.poll(() => loudness(page)).toBeGreaterThan(0.1);
  await page.keyboard.press("Space");
  await button(page, "Keep").waitFor();
  await page.keyboard.press("Enter");
  await shown("Find").waitFor();

  // Leaving part way keeps what is done, and drops what is not.
  await recordOne(page);
  await button(page, "Back to the grown-ups' page").click();
  await button(page, "Home").click();
  expect(await voiceOfPalette(page)).toBe("mine");
  await page.reload();
  expect(await voiceOfPalette(page)).toBe("mine");

  // Erasing what the child has learned leaves the voice alone.
  await openVoice(page);
  await expect(page.getByText("2 of 220 recorded")).toBeVisible();
  await page.locator("summary", { has: page.getByRole("img", { name: "Time limits" }) }).click();
  await button(page, "Erase all progress").click();
  await page.getByText("Yes, erase everything").click();
  await page.locator("summary", { has: page.getByRole("img", { name: "Wiz's voice" }) }).click();

  // Back to the built-in voice: one clip, then all of them.
  await button(page, "Go on recording your voice").click();
  await shown("Find").waitFor();
  await button(page, "All clips").click();
  await page.getByRole("button", { name: "Which color do you like best? recorded" }).click();
  await button(page, "Use the built-in voice").click();
  await expect(page.getByText("1 of 220 recorded")).toBeVisible();
  await button(page, "Back to the grown-ups' page").click();
  await button(page, "Home").click();
  expect(await voiceOfPalette(page)).toBe("built-in");
  await openVoice(page);
  await button(page, "Go back to the built-in voice").click();
  await button(page, "Yes, delete all 1 recordings").click();
  await button(page, "Record your voice").waitFor();
});

test("the microphone is only on while recording, and is let go afterwards", async ({ page }) => {
  await page.addInitScript(() => {
    window.tracks = [];
    const ask = navigator.mediaDevices.getUserMedia.bind(navigator.mediaDevices);
    navigator.mediaDevices.getUserMedia = async (wanted) => {
      const stream = await ask(wanted);
      window.tracks.push(...stream.getTracks());
      return stream;
    };
  });
  const states = () => page.evaluate(() => window.tracks.map((t) => t.readyState));
  await start(page);
  await openVoice(page);
  await button(page, "Record your voice").click();
  await button(page, "Skip").click();
  expect(await states()).toEqual([]);
  await button(page, "Record").click();
  await button(page, "Stop").waitFor();
  expect(await states()).toEqual(["live"]);
  await button(page, "Back to the grown-ups' page").click();
  await expect.poll(states).toEqual(["ended"]);
});

test("a blocked or silent microphone is explained", async ({ page }) => {
  await page.addInitScript(() => {
    navigator.mediaDevices.getUserMedia = async () => {
      if (!window.quiet) throw new DOMException("no", "NotAllowedError");
      return new AudioContext().createMediaStreamDestination().stream;
    };
  });
  await start(page);
  await openVoice(page);
  await button(page, "Record your voice").click();
  await button(page, "Record").click();
  await page.getByText("The microphone is blocked").waitFor();
  await page.evaluate(() => (window.quiet = true));
  await button(page, "Record").click();
  await button(page, "Stop").click();
  await page.getByText("Nothing was heard").waitFor();
  await button(page, "Record").waitFor();
});
