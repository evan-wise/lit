# Lit

Reading app for children aged about 3 to 6. The owner's brief is `docs/BRIEF.md`.

## Commands

- `scripts/check.sh`: formatting, lints, tests. Run before every commit.
- `scripts/check.sh --browser`: also plays the built app in a browser.
- `cd crates/lit-app && dx serve`: run the app. `dx` must be the same version as
  the `dioxus` library (0.7.10).

## Decisions

- No ads, no analytics, no accounts. Nothing about a child leaves the device.
- Lit will be a B Corp: for-profit, with early literacy as its mission. Nothing that
  helps a child learn to read is ever behind a payment.
- No coins, streaks or promised rewards. Reasons in `docs/research/early-reading.md`.
- Teaching rules live in `lit-core`, which must stay free of UI, clock and storage.
- The child's screens use pictures and sound. Words on screen are for grown-ups, or
  are the thing being taught.
- Never mark a spoken answer wrong automatically.
- Letters are always drawn from `letter-strokes.txt`, not a font: most fonts have a
  two-storey `a` and `g`, which is not what children write.
- Research documents mark how each source was read. Keep doing that.

## Traps

- The app is still unstyled. The chosen design is `design/book-street.html`.
- A new spoken prompt must be added in both `scripts/voice/clips.mjs` and
  `PROMPTS` in `platform.rs`, or it will be missing offline.
- `c`, `k` and `q` share a sound. Never offer two of them as answers to a sound.

## Working style

Small commits, ideally under 100 lines.
