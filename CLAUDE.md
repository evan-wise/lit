# Lit

Reading app for children aged about 3 to 6. The owner's brief is
`docs/BRIEF.md`.

## Commands

- `scripts/check.sh`: formatting, lints, tests. Run before every commit.
- `scripts/check.sh --browser`: also plays the built app in a browser.
- `git ls-files '*.md' | xargs biome check --write`: format Markdown with Biome
  2.6. Rust uses rustfmt and clippy.
- `node scripts/ear/build.mjs`: make Wiz's speech model, which is not in git.
  The check and Android scripts run it too.
- `cd crates/lit-app && dx serve`: run the app. `dx` must be the same version as
  the `dioxus` library (0.7.10).
- `scripts/android.sh`: build `target/lit.apk`. Our manifest, activity and icon
  are in `crates/lit-app/android/`.

## Decisions

- No ads, no analytics, no accounts. Nothing about a child leaves the device.
- Lit will be a B Corp: for-profit, with early literacy as its mission. Nothing
  that helps a child learn to read is ever behind a payment.
- No coins, streaks or promised rewards. Reasons in
  `docs/research/early-reading.md`.
- Teaching rules live in `lit-core`, which must stay free of UI, clock and
  storage.
- The child's screens use pictures and sound. Words on screen are for grown-ups,
  or are the thing being taught.
- Never mark a spoken answer wrong automatically. The device may listen, but
  only to say yes, and only if a grown-up has turned it on.
- A backwards letter that makes a different letter (`b`/`d`, `p`/`q`) never
  counts: the child gets the letter to copy. A backwards `s` is still an `s`.
- Letters are always drawn from `letter-strokes.txt`, not a font: most fonts
  have a two-storey `a` and `g`, which is not what children write.
- A grown-up sets the app up: household, PIN, the child's name and pictures. The
  PIN only keeps small children out; it is not security, so it is stored as is.
- Research documents mark how each source was read. Keep doing that.

## Traps

- The app's look is Book Street (`docs/design.md`). Colours come from the
  child's favourite through `palette.rs`, as CSS variables; never hard-code a
  paint in a screen.
- A new letter keyword or word needs a drawing in `pictures.svg` and voice
  clips.
- A new spoken prompt must be added in both `scripts/voice/clips.mjs` and
  `PROMPTS` in `platform.rs`, or it will be missing offline.
- Words Wiz's speech model can tell apart are listed in `scripts/ear/build.mjs`.
  What was measured, and on whom, is in `docs/research/speech.md`.
- A new story needs a scene for every page in `scenes.rs`, and clips: in
  `scripts/voice`, `npm run generate -- --stories`. Story words must be ones a
  child can sound out. Tests check the scenes and the words.
- Saved looks hold positions in `SKINS`, `HAIR_COLOURS` and `FAVOURITES`. Only
  add to the end of those lists.
- `c`, `k` and `q` share a sound. Never offer two of them as answers to a sound.
- Keep `allowBackup` off in the Android manifest: it would copy the child's data
  to Google.

## Working style

Small commits, ideally under 100 lines.
