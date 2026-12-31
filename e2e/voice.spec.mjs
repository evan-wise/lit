// Recording the app's voice. The browser's pretend microphone beeps once a second.
import { CLIPS, expect, test } from "./app.mjs";

test.use({
  permissions: ["microphone"],
  launchOptions: {
    args: [
      "--use-fake-device-for-media-stream",
      "--use-fake-ui-for-media-stream",
    ],
  },
});

const VOICE = "Wiz's voice";
const back = (app) => app.button("Back to the grown-ups' page").click();
const shown = (app, text) =>
  app.page
    .locator(".words")
    .getByRole("img", { name: text, exact: true })
    .waitFor();

/** Notes whose voice is heard, "mine" or "built-in", in `window.heard`. */
const listen = (page) =>
  page.addInitScript(() => {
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

/** Opens the palette, which says "Which color do you like best?". */
async function voiceOfPalette(app) {
  await app.page.evaluate(() => (window.heard = []));
  await app.button("Choose a colour").click();
  await expect.poll(() => app.page.evaluate(() => window.heard.length)).toBe(1);
  const [whose] = await app.page.evaluate(() => window.heard);
  await app.button("Home").click();
  return whose;
}

/** Waits until the microphone has picked up a beep. */
async function beep(app) {
  await app.button("Stop").waitFor();
  const level = app.page.locator(".level");
  await expect
    .poll(() =>
      level.evaluate((e) => Number(e.style.getPropertyValue("--loud"))),
    )
    .toBeGreaterThan(0.1);
}

async function recordOne(app, start = "Record") {
  await app.button(start).click();
  await beep(app);
  await app.button("Stop").click();
  await app.button("Keep").waitFor();
}

test("a recording takes the place of the built-in clip until it is removed", async ({
  app,
  page,
}) => {
  await listen(page);
  await app.setUp();
  expect(await voiceOfPalette(app)).toBe("built-in");

  await app.grownUps(async () => {
    await app.open(VOICE);
    await app.shot("Voice-about");
    await app.button("Record your voice").click();

    // Keeping a clip moves on to the next one, and shows how far along we are.
    await shown(app, "Hello! I'm Wiz.");
    await app.shot("Voice-ready");
    await recordOne(app);
    await recordOne(app, "Again");
    await app.shot("Voice-taken");
    await app.button("Keep").click();
    await shown(app, "Which color do you like best?");
    await expect(page.getByText(`1 of ${CLIPS} recorded`)).toBeVisible();

    // With a keyboard, the one main button does it all.
    await page.keyboard.press("Space");
    await beep(app);
    await page.keyboard.press("Space");
    await app.button("Keep").waitFor();
    await page.keyboard.press("Enter");
    await shown(app, "Find");

    // Leaving part way keeps what is done, and drops what is not.
    await recordOne(app);
    await back(app);
  });
  expect(await voiceOfPalette(app)).toBe("mine");
  await page.reload();
  expect(await voiceOfPalette(app)).toBe("mine");

  // Erasing what the child has learned leaves the voice alone.
  await app.grownUps(app.erase);
  await app.grownUps(async () => {
    await app.open(VOICE);
    await expect(page.getByText(`2 of ${CLIPS} recorded`)).toBeVisible();

    // Back to the built-in voice for one clip.
    await app.button("Go on recording your voice").click();
    await shown(app, "Find");
    await app.button("All clips").click();
    await app.shot("Voice-contents");
    await app.button("Which color do you like best? recorded").click();
    await app.button("Use the built-in voice").click();
    await expect(page.getByText(`1 of ${CLIPS} recorded`)).toBeVisible();
    await back(app);
  });
  expect(await voiceOfPalette(app)).toBe("built-in");

  // And for all of them.
  await app.grownUps(async () => {
    await app.open(VOICE);
    await app.button("Go back to the built-in voice").click();
    await app.button("Yes, delete all 1 recordings").click();
    await app.button("Record your voice").waitFor();
  });
});

test("any clip can be found in the contents, and heard", async ({
  app,
  page,
}) => {
  await app.setUp();
  await app.grownUps(async () => {
    await app.open(VOICE);
    await app.button("Record your voice").click();
    await app.button("All clips").click();
    await app.button("All pages").click();
    await expect(page.locator(".contents button")).toHaveCount(8);
    await app.open("Letter sounds");
    await app.button("sh").click();
    await shown(app, "sh");
    await Promise.all([
      page.waitForResponse((r) => r.url().includes("/sound_sh.")),
      app.button("Hear it").click(),
    ]);
    // The list opens again where the clip is.
    await app.button("All clips").click();
    await expect(page.getByRole("region")).toHaveAccessibleName(
      "Letter sounds",
    );
    await app.button("Back to recording").click();
    await app.button("Back").click();
    await shown(app, "z");
    await back(app);
  });
});

/** Notes every microphone opened, for `microphone` to look at. */
const watchMicrophone = (page) =>
  page.addInitScript(() => {
    window.tracks = [];
    const ask = navigator.mediaDevices.getUserMedia.bind(
      navigator.mediaDevices,
    );
    navigator.mediaDevices.getUserMedia = async (wanted) => {
      const stream = await ask(wanted);
      window.tracks.push(...stream.getTracks());
      return stream;
    };
  });
const microphone = (page) =>
  page.evaluate(() => window.tracks.map((t) => t.readyState));

test("the microphone is asked for only to record, and let go on leaving", async ({
  app,
  page,
}) => {
  await watchMicrophone(page);
  const states = () => microphone(page);
  await app.setUp();
  await app.grownUps(async () => {
    await app.open(VOICE);
    await app.button("Record your voice").click();
    await app.button("Skip").click();
    expect(await states()).toEqual([]);
    await app.button("Record").click();
    await beep(app);
    await app.shot("Voice-recording");
    expect(await states()).toEqual(["live"]);
    await back(app);
    await expect.poll(states).toEqual(["ended"]);
  });
});

test("a blocked or silent microphone is explained", async ({ app, page }) => {
  await page.addInitScript(() => {
    navigator.mediaDevices.getUserMedia = async () => {
      if (!window.quiet) throw new DOMException("no", "NotAllowedError");
      return new AudioContext().createMediaStreamDestination().stream;
    };
  });
  await app.setUp();
  await app.grownUps(async () => {
    await app.open(VOICE);
    await app.button("Record your voice").click();
    await app.button("Record").click();
    await page.getByText("The microphone is blocked").waitFor();
    await page.evaluate(() => (window.quiet = true));
    await app.button("Record").click();
    await app.button("Stop").click();
    await page.getByText("Nothing was heard").waitFor();
    await app.button("Record").waitFor();
    await back(app);
  });
});

test("hiding the app lets the microphone go, and recording still works after", async ({
  app,
  page,
}) => {
  await watchMicrophone(page);
  await app.setUp();
  await app.grownUps(async () => {
    await app.open(VOICE);
    await app.button("Record your voice").click();
    await app.button("Record").click();
    await beep(app);
    await page.evaluate(() => {
      Object.defineProperty(document, "hidden", {
        value: true,
        configurable: true,
      });
      document.dispatchEvent(new Event("visibilitychange"));
      delete document.hidden;
    });
    await expect.poll(() => microphone(page)).toEqual(["ended"]);
    await app.button("Stop").click();
    await page.getByText("Nothing was heard").waitFor();
    await recordOne(app);
    await app.button("Keep").click();
    await expect(page.getByText(`1 of ${CLIPS} recorded`)).toBeVisible();
    await back(app);
  });
});

test("a recording that cannot be saved is not lost without a word", async ({
  app,
  page,
}) => {
  await app.setUp();
  await app.grownUps(async () => {
    await app.open(VOICE);
    await app.button("Record your voice").click();
    await recordOne(app);
    await page.evaluate(() => {
      const put = IDBObjectStore.prototype.put;
      IDBObjectStore.prototype.put = () => {
        IDBObjectStore.prototype.put = put;
        throw new DOMException("full", "QuotaExceededError");
      };
    });
    await app.button("Keep").click();
    await page.getByText("That could not be saved").waitFor();
    await app.button("Keep").click();
    await expect(page.getByText(`1 of ${CLIPS} recorded`)).toBeVisible();
    await back(app);
  });
});
