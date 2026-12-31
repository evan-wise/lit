// Takes pictures of any screens, for judging the design quickly.
//
//   npm run look                        every screen, wide and tall
//   npm run look -- home letters        only these (`--list` names them)
//   npm run look -- home --watch        again whenever a drawing or style changes
//   npm run look -- right-bus --film    how it moves, as a strip of moments
//   npm run look -- home --with a.css --with b.css    variants, side by side
//
// Also: --size wide,tall,phone,small  --colour pink,green  --out folder  --rust
//
// Styles and drawings are read from disk each time, over whatever is in the app as
// last built, so changes to them need no build. After changing Rust, add --rust.
// A variant is a CSS file. One beside it called the same but .js runs in the page
// after it, and may change anything.
import { execFileSync } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  readFileSync,
  statSync,
  watch,
  writeFileSync,
} from "node:fs";
import { cpus, loadavg } from "node:os";
import { basename, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { chromium } from "@playwright/test";
import { App } from "../../e2e/app.mjs";
import { serve } from "../../e2e/server.mjs";
import { learn, remember, SCENES } from "./scenes.mjs";

const ROOT = fileURLToPath(new URL("../..", import.meta.url));
const APP = join(ROOT, "crates/lit-app");
const SIZES = {
  wide: { width: 1024, height: 768 },
  tall: { width: 390, height: 844 },
  phone: { width: 844, height: 390 },
  small: { width: 320, height: 568 },
};
const COLOURS = {
  red: "#f5333f",
  orange: "#ff7d1f",
  yellow: "#ffd21f",
  green: "#17b26a",
  turquoise: "#16c5c0",
  blue: "#2a6bff",
  purple: "#8247f5",
  pink: "#ff7ab8",
};
/** Moments of a film, in milliseconds. */
const MOMENTS = [0, 100, 200, 350, 500, 750, 1000, 1400, 1900];

const { values: opt, positionals } = parseArgs({
  allowPositionals: true,
  options: {
    size: { type: "string", default: "wide,tall" },
    colour: { type: "string", default: "blue" },
    with: { type: "string", multiple: true, default: [] },
    out: { type: "string", default: join(ROOT, "target/look") },
    film: { type: "boolean" },
    watch: { type: "boolean" },
    rust: { type: "boolean" },
    list: { type: "boolean" },
  },
});
if (opt.list) {
  console.log(Object.keys(SCENES).join("\n"));
  process.exit();
}
const pick = (names, from, what) => {
  for (const n of names)
    if (!from[n])
      throw new Error(`No ${what} "${n}". There is: ${Object.keys(from)}`);
  return names;
};
const scenes = pick(
  positionals.length ? positionals : Object.keys(SCENES),
  SCENES,
  "screen",
);
const sizes = pick(opt.size.split(","), SIZES, "size");
const colours = pick(opt.colour.split(","), COLOURS, "colour");
const variants = [null, ...opt.with.map((f) => resolve(f))].slice(
  opt.with.length > 1 ? 1 : 0,
);

const read = (path) => readFileSync(path, "utf8");
/** The files `main.rs` and `art.rs` put in the page, in their order. */
const included = (source, kind) =>
  [...read(join(APP, "src", source)).matchAll(/include_str!\("\.\.\/(.*?)"\)/g)]
    .map((m) => m[1])
    .filter((f) => f.endsWith(kind))
    .map((f) => read(join(APP, f)))
    .join("\n");

async function dress(page, variant) {
  await page.evaluate(
    ({ css, svg, extra, js }) => {
      document.querySelector("#main style").textContent = css;
      document.querySelector("#pic-moon").closest("div").innerHTML =
        // As `inked` in hand.rs does.
        svg.replace(/fill="#(\w+)"/g, (flat, hex) =>
          document.getElementById(`ink-${hex}`)
            ? `fill="url(#ink-${hex})"`
            : flat,
        );
      if (extra)
        document.body.append(
          Object.assign(document.createElement("style"), {
            textContent: extra,
          }),
        );
      if (js) new Function(js)();
    },
    {
      css: included("main.rs", ".css"),
      svg: included("art.rs", ".svg"),
      extra: variant && read(variant),
      js:
        variant && existsSync(variant.replace(/css$/, "js"))
          ? read(variant.replace(/css$/, "js"))
          : null,
    },
  );
}

/** Stops everything that moves at this moment after it began. */
const freeze = (page, ms) =>
  page.evaluate((ms) => {
    for (const a of document.getAnimations()) {
      a.pause();
      a.currentTime = ms;
    }
  }, ms);

async function shoot(browser, url, { scene, size, colour, variant }) {
  const context = await browser.newContext({
    viewport: SIZES[size],
    baseURL: url,
    serviceWorkers: "block",
  });
  context.setDefaultTimeout(25_000); // Long, for a busy computer.
  const page = await context.newPage();
  // A film starts at the first moment, so everything in a question waits for it.
  if (opt.film)
    await page.addInitScript(() => {
      const wait = () => {
        for (const a of document.getAnimations())
          if (a.effect?.target?.closest?.(".desk, .street:not(.entering)"))
            a.pause();
        requestAnimationFrame(wait);
      };
      wait();
    });
  const name = [
    scene,
    size,
    colours.length > 1 && colour,
    variant && basename(variant, ".css"),
  ]
    .filter(Boolean)
    .join("-");
  try {
    await SCENES[scene](new App(page), COLOURS[colour]);
    await page.locator("#main :is(.child, .adult)").first().waitFor();
    await dress(page, variant);
    const shots = [];
    const take = async (file) => {
      const path = join(opt.out, `${file}.png`);
      await page.screenshot({ path });
      shots.push(path);
    };
    if (opt.film)
      for (const ms of MOMENTS) {
        await freeze(page, ms);
        await take(`${name}-${String(ms).padStart(4, "0")}`);
      }
    else {
      await freeze(page, 2600); // Everything has arrived by then.
      await take(name);
    }
    return { name, shots };
  } catch (e) {
    return { name, shots: [], error: e.message.split("\n")[0] };
  } finally {
    await context.close();
  }
}

/** Everything on one page, to look at in one go. */
async function sheet(browser, results) {
  const height = opt.film ? 200 : 380;
  const row = ({ name, shots, error }) =>
    `<figure><figcaption>${name}${error ? ` failed: ${error}` : ""}</figcaption>${shots
      .map(
        (s) =>
          `<img src="data:image/png;base64,${readFileSync(s, "base64")}" height="${height}">`,
      )
      .join("")}</figure>`;
  const page = await browser.newPage({
    viewport: { width: 1900, height: 900 },
  });
  await page.setContent(
    `<style>body{margin:12px;background:#e6e6ea;font:15px system-ui;display:flex;flex-wrap:wrap;gap:12px}
     figure{margin:0}img{margin-right:5px;vertical-align:top}</style>${results.map(row).join("")}`,
  );
  const path = join(opt.out, "sheet.png");
  await page.screenshot({ path, fullPage: true });
  await page.close();
  return path;
}

async function round(browser, url) {
  const began = Date.now();
  if (opt.rust)
    execFileSync(
      "dx",
      ["build", "--platform", "web", "--release", "--base-path", "lit"],
      { cwd: APP, stdio: ["ignore", "ignore", "inherit"] },
    );
  // Learned from the app again only once it has been built again.
  const known = join(ROOT, "target/look/known.json");
  const built = join(ROOT, "target/dx/lit-app/release/web/public/index.html");
  const changed = (path) => statSync(path, { throwIfNoEntry: false })?.mtimeMs;
  if ((changed(known) ?? 0) > changed(built)) remember(JSON.parse(read(known)));
  else {
    const context = await browser.newContext({
      baseURL: url,
      serviceWorkers: "block",
    });
    const page = await context.newPage();
    const learned = await learn(new App(page), COLOURS.blue);
    mkdirSync(join(ROOT, "target/look"), { recursive: true });
    writeFileSync(known, JSON.stringify(learned));
    await context.close();
  }

  const jobs = scenes.flatMap((scene) =>
    sizes.flatMap((size) =>
      colours.flatMap((colour) =>
        variants.map((variant) => ({ scene, size, colour, variant })),
      ),
    ),
  );
  const results = [];
  let next = 0;
  const worker = async () => {
    while (next < jobs.length) {
      const i = next++;
      results[i] = await shoot(browser, url, jobs[i]);
    }
  };
  // Fewer on a computer that is busy already, or they would all run out of time.
  const free = Math.floor((cpus().length - loadavg()[0]) / 2);
  const length = Math.min(8, Math.max(2, free));
  await Promise.all(Array.from({ length }, worker));
  const path = await sheet(browser, results);
  for (const r of results) if (r.error) console.error(`${r.name}: ${r.error}`);
  console.log(
    `${results.length} in ${((Date.now() - began) / 1000).toFixed(1)}s: ${path}`,
  );
  return results.every((r) => !r.error);
}

mkdirSync(opt.out, { recursive: true });
const server = await serve();
const browser = await chromium.launch();
const good = await round(browser, server.url);
if (opt.watch) {
  let waiting;
  let busy = false;
  const again = () => {
    clearTimeout(waiting);
    waiting = setTimeout(async () => {
      if (busy) return again();
      busy = true;
      await round(browser, server.url).catch((e) => console.error(e.message));
      busy = false;
    }, 150);
  };
  const folders = [join(APP, "assets"), join(APP, "assets/css")];
  if (opt.rust) folders.push(join(APP, "src"));
  for (const f of [...folders, ...opt.with.map((f) => resolve(f))])
    watch(f, again);
  console.log("Watching. Ctrl+C stops.");
} else {
  await browser.close();
  await server.stop();
  process.exitCode = good ? 0 : 1;
}
