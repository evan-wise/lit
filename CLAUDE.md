# Lit

Reading app for children aged about 3 to 6. The owner's brief is
`docs/BRIEF.md`.

## Commands

- `scripts/check.sh`: formatting, lints, tests. Run before every commit.
- `scripts/check.sh --browser`: also plays the built app in a browser.
- `npm test -- stories`: plays only the browser tests in `e2e/stories.spec.mjs`,
  on the app as last built. Page and console errors fail a test.
- `npm install` sets up a pre-commit hook that formats what is staged: Rust with
  rustfmt, the rest with Biome. In a worktree use `HUSKY=0 npm install`: the
  hook setting is shared by every checkout.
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
- A grown-up judges spoken answers. Lit is made to be used together, so the
  device never listens. It did once, and was too slow for small children
  (`docs/research/speech.md`).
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
  clips: in `scripts/voice`, `npm run generate -- --missing`. If its picture
  looks like another's, add both to `LOOK_ALIKE` in `words.rs`.
- `sh`, `ch`, `th` and `ck` are one sound and one spelling tile. Split words
  with `words::sounds`, never by character.
- Every voice clip is listed in `lit-core/src/clips.rs`; the app and the scripts
  read it there. A test checks that each has a file.
- A new story needs a scene for every page in `scenes.rs`, and clips: in
  `scripts/voice`, `npm run generate -- --missing`. Story words must be ones a
  child can sound out. Tests check the scenes and the words.
- Screens change progress, colours and the family through `Game` (`game.rs`),
  which also saves. Whose turn it is lives in `Players`, without any UI.
- What is said is a `voice::Line`, never a clip name typed by hand.
- Browser tests start from what setup saves (`setUp` in `e2e/app.mjs`). A test
  compares that with setup done by hand, so change both together.
- Each child's progress and colour are saved under their number: `lit-progress`
  for the first child, then `lit-progress-1` and so on. A `Player` keeps them
  together with that number. Numbers are never used again.
- New buttons in `.main` ignore presses for a moment (`settle` in
  `questions.css`), or a double tap on "Next" would answer the next question.
  Nothing may zoom.
- On the child's screens `platform/press.js` makes the clicks, and swallows the
  browser's own, which are lost when a small finger slides or rests. Things to
  press must be a `button` or a `Spot`. Movement on a press comes from there
  too. `data-wiggle` says whether a thing wiggles (`wiggle.js`); ways out do
  not.
- A wrong answer never gets a sound or a funny movement of its own.
- Saved looks hold positions in `SKINS`, `HAIR_COLOURS` and `FAVOURITES`. Only
  add to the end of those lists.
- `c`, `k` and `q` share a sound. Never offer two of them as answers to a sound.
- Build for phones with `scripts/android.sh`. A phone may refuse an update built
  elsewhere, and uninstalling erases the child's progress. Never hand over an APK
  built with `--unchecked`.
- Keep `allowBackup` off in the Android manifest: it would copy the child's data
  to Google.

## Engineering Considerations

- Small commits, ideally under 100 lines.
- Commit directly to main. You can use branches and worktrees to stage
  independent streams of work, but replay these onto main in small commits.
  Don't wait for permission.
- Encode program state and invariants into types.
- Use proof types to stop invalid computations at compile time.
- Strict performance constraints: things must work locally, with slow or no
  internet after initial download, app must feel smooth and responsive.
- Take care to ensure forward-safe migrations from now on. The app is in active
  use, albeit for testing.
