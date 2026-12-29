// Writes Android's icons from crates/lit-app/assets/icon.svg:
//
//   node scripts/icon.mjs
//
// Android draws its own kind of file, and from version 8 cuts the icon to a shape of
// its choosing, so Wiz is smaller there and the colour behind him separate.
import { readFileSync, writeFileSync } from "node:fs";

const app = new URL("../crates/lit-app/", import.meta.url);
const svg = readFileSync(new URL("assets/icon.svg", app), "utf8");
const attribute = (tag, name) =>
  tag.match(new RegExp(` ${name}="([^"]*)"`))?.[1];

const [, x, y, scale] = svg.match(/translate\((\S+) (\S+)\) scale\((\S+)\)/);
const behind = attribute(svg.match(/<rect[^>]*>/)[0], "fill");
const colour = (hex) => (hex.length === 4 ? hex.replace(/\w/g, "$&$&") : hex);

const paths = [...svg.matchAll(/<path[^>]*>/g)].map(([tag]) => {
  const [fill, stroke] = [attribute(tag, "fill"), attribute(tag, "stroke")];
  return [
    `<path android:pathData="${attribute(tag, "d")}"`,
    fill !== "none" && `android:fillColor="${colour(fill)}"`,
    stroke &&
      `android:strokeColor="${colour(stroke)}" android:strokeWidth="${attribute(tag, "stroke-width")}" android:strokeLineCap="round" android:strokeLineJoin="round"`,
    "/>",
  ]
    .filter(Boolean)
    .join(" ");
});

const drawing = (size, before = []) =>
  [
    `<?xml version="1.0" encoding="utf-8"?>`,
    `<!-- Made by scripts/icon.mjs. -->`,
    `<vector xmlns:android="http://schemas.android.com/apk/res/android"`,
    `    android:width="108dp"`,
    `    android:height="108dp"`,
    `    android:viewportWidth="108"`,
    `    android:viewportHeight="108">`,
    ...before.map((p) => `    ${p}`),
    `    <group android:scaleX="${size}" android:scaleY="${size}" android:translateX="${x}" android:translateY="${y}">`,
    ...paths.map((p) => `        ${p}`),
    `    </group>`,
    `</vector>`,
    ``,
  ].join("\n");

const save = (name, text) =>
  writeFileSync(new URL(`android/res/${name}.xml`, app), text);
save("drawable/lit_wiz", drawing(0.35));
save(
  "drawable/lit_icon",
  drawing(scale, [
    `<path android:pathData="M0 0H108V108H0Z" android:fillColor="${behind}" />`,
  ]),
);
save(
  "drawable-v26/lit_icon",
  `<?xml version="1.0" encoding="utf-8"?>
<!-- Made by scripts/icon.mjs. -->
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background>
        <color android:color="${behind}" />
    </background>
    <foreground android:drawable="@drawable/lit_wiz" />
</adaptive-icon>
`,
);
