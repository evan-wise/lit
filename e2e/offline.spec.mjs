import { readdirSync } from "node:fs";
import { test as base, expect } from "./app.mjs";
import { serve } from "./server.mjs";

const CLIPS = readdirSync(
  new URL("../crates/lit-app/assets/voice", import.meta.url),
);

/** This test has its own server, so that it can be switched off. */
const test = base.extend({
  // biome-ignore lint/correctness/noEmptyPattern: Playwright needs the braces.
  server: async ({}, use) => {
    const server = await serve();
    await use(server);
    await server.stop();
  },
  baseURL: ({ server }, use) => use(server.url),
});
test.use({ serviceWorkers: "allow" });

test("with no connection, the app still opens and speaks", async ({
  app,
  page,
  context,
  server,
}) => {
  await app.setUp();
  const kept = () =>
    page.evaluate(async () =>
      (await (await caches.open("lit")).keys()).map((r) =>
        r.url.split("/").at(-1),
      ),
    );
  await expect
    .poll(kept, { timeout: 30_000 })
    .toEqual(expect.arrayContaining(CLIPS));

  await server.stop();
  await context.setOffline(true);
  await page.reload();
  await app.button("Play").click();
  const size = await page.evaluate(async () => {
    const reply = await fetch("assets/voice/word_web.mp3");
    return reply.ok && (await reply.blob()).size;
  });
  expect(size).toBeGreaterThan(1000);
  await app.answer("right");
});

test("a file that an update took away still comes from the copy", async ({
  app,
  page,
}) => {
  await app.setUp();
  const text = await page.evaluate(async () => {
    await navigator.serviceWorker.ready;
    const cache = await caches.open("lit");
    await cache.put("assets/old.js", new Response("kept"));
    return (await fetch("assets/old.js")).text();
  });
  expect(text).toBe("kept");
});
