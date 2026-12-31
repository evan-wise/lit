# Lit

Reading app for children aged about 3 to 6, in Rust and Dioxus, for the web and
Android. It is in use, so saved progress is real. The owner's brief is
`docs/BRIEF.md`; `README.md` has setup and a map of the code.

## Commands

- `scripts/check.sh`: formatting, lints, tests. Run before every commit. Add
  `--browser` to also build the app and play it in a browser.
- `npm test -- stories`: only `e2e/stories.spec.mjs`, on the app as last built.
  Page and console errors fail a test.
- `cd crates/lit-app && dx serve`: run the app. `dx` must be the same version as
  the `dioxus` library (0.7.10).
- `scripts/android.sh`: build `target/lit.apk`, with our manifest, activity and
  icon from `crates/lit-app/android/`.
- `cd scripts/voice && npm run generate -- --missing`: make the voice clips that
  have no file yet.
- `npm install`: also sets up the pre-commit formatter. In a worktree use
  `HUSKY=0 npm install`, as every checkout shares the hook setting.

## Working style

- Small commits, ideally under 100 lines, directly on main. Don't wait for
  permission. Replay work from branches and worktrees onto main the same way.
- Encode state and invariants in types, and use proof types so that invalid
  computations do not compile.
- After the first download everything must work locally, with slow or no
  internet, and feel smooth and responsive.
- Research documents mark how each source was read. Keep doing that.

## Issues

- Work to do is tracked in
  [GitHub issues](https://github.com/evan-wise/lit/issues), not in documents.
  Documents say how things are, and why.
- Each issue has one label for who it is for: `Human` for what needs a person's
  ears, hands or decision, `Agent` for what a coding agent can do. Split one
  that needs both.
- Issues are public. Leave out anything personal: names, how a child is doing,
  devices, and anything about signing keys.
- Open one for work that is put off or found on the way. Close it from the
  commit that finishes it, with `Closes #12`.

## Product decisions

- No ads, no analytics, no accounts. Nothing about a child leaves the device.
- Lit will be a B Corp: for-profit, with early literacy as its mission. Nothing
  that helps a child learn to read is ever behind a payment.
- No coins, streaks or promised rewards (`docs/research/early-reading.md`). A
  wrong answer never gets a sound or a funny movement of its own.
- The child's screens use pictures and sound. Words on screen are for grown-ups,
  or are the thing being taught.
- A grown-up judges spoken answers; the device never listens. Lit is made to be
  used together, and listening proved too slow (`docs/research/speech.md`).
- A grown-up sets the app up: household, PIN, the child's name and pictures. The
  PIN only keeps small children out, so it is stored as is.

## Teaching

- Sittings grow from 10 questions to 16 as new kinds of question open, unless a
  grown-up keeps them short (`sittings.rs`).
- What turns up (places, clothes for Wiz) is never promised, counted or shown
  before it is there (`surprises.rs`). What a question is on and the party after
  it go by turns, and never depend on the answer.
- Teaching rules live in `lit-core`, which stays free of UI, clock and storage.
- `sh`, `ch`, `th` and `ck` are one sound and one spelling tile. Split words
  with `words::sounds`, never by character.
- A capital is taught as a pair with its small letter, once that is known by
  name and sound. Its skill's target is the small letter; `Skill::on_block` and
  `in_full` give what is shown.
- `c`, `k` and `q` share a sound. Never offer two of them as answers to a sound.
- A backwards letter that makes a different letter (`b`/`d`, `p`/`q`) never
  counts: the child gets the letter to copy. A backwards `s` is still an `s`.
- Draw letters from `letter-strokes.txt`, never a font: most fonts have a
  two-storey `a` and `g`, which is not what children write.

## Adding words, stories and speech

- A new letter keyword or word needs a drawing in `pictures.svg` and voice
  clips. If its picture looks like another's, add both to `LOOK_ALIKE` in
  `words.rs`.
- A new story needs a scene for every page in `scenes.rs`, and voice clips. Its
  words must be ones a child can sound out.
- To check clips by ear, build with `scripts/android.sh --developer` (or add
  `#developer` to the address on the web): "Wiz's voice" then has a page for it.
  `cd scripts/voice && npm run notes` lists what was noted on a plugged-in
  phone.
- `lit-core/src/clips.rs` lists every voice clip, for the app and the scripts.
  In code, what is said is a `voice::Line`, never a clip name typed by hand.

## Saved data

- Every change must still load what older versions saved. A save that does not
  parse is silently treated as missing, which loses the child's progress. Give
  new fields `#[serde(default)]` and renamed ones an `alias`, and test with an
  old save.
- Saved looks hold positions in `SKINS`, `HAIR_COLOURS` and `FAVOURITES`, and
  what Wiz wears in `WARDROBE`. Only add to the end of those lists.
- Progress and colour are saved under the child's number (`lit-progress`, then
  `lit-progress-1` and so on), which a `Player` keeps with them. Never reuse a
  number.
- Screens change progress, colours and the family only through `Game`, which
  also saves. Whose turn it is lives in `Players`, without any UI.
- Saved data belongs to one web address and one Android key. Never set a custom
  domain on GitHub Pages, or change either, outside the plan in
  `docs/migration.md`.
- The app is served from `/lit/`. Never write an address that starts with `/`.

## Screens

- The look is Book Street (`docs/design.md`). Colours come from the child's
  favourite through `palette.rs`, as CSS variables. Never hard-code a paint in a
  screen.
- The way out is in the top right corner of every page but the street, which has
  the grown-ups there.
- Things to press must be a `button` or, on the child's screens, a `Spot`.
  `platform/press.js` makes their clicks and movement on every page, and
  swallows the browser's own clicks, which are lost when a finger slides, rests
  or overlaps another. Keys to type on have `data-now`, and count as they are
  touched.
- `data-poke` is for things that are only fun or can be heard again. They skip
  the wait after a press, so never put it on anything that answers, leaves or
  goes on.
- Nothing that must be pressed may keep moving: small fingers miss it, and
  Playwright waits for it to stop.
- `data-rest="no"` is for the way out and Wiz, where hands lie: a press longer
  than 0.7 seconds on them is a resting hand, and does nothing. Answers have no
  such limit.
- `data-wiggle` says whether a thing wiggles (`wiggle.js`). Ways out do not.
- Nothing on a child's screen can be pressed while it arrives or just after a
  press (`hold` in `press.js`), or a double tap on "Next" would answer the next
  question. Call `platform::hold` where something else happens that should be
  seen.
- A colour new to a drawing needs an ink in `DRAWN` in `hand.rs`, for its grain.
- The app's icon is `assets/icon.svg`. Run `node scripts/icon.mjs` after
  changing it.
- To see a change, run `npm run look` and open `target/look/sheet.png`; `--film`
  shows movement. Names of `@keyframes` are shared by every stylesheet.
- Nothing may zoom.
- Browser tests start from what setup saves (`setUp` in `e2e/app.mjs`). A test
  compares that with setup done by hand, so change both together.

## Android

- Build for phones with `scripts/android.sh`. A phone may refuse an update built
  elsewhere, and uninstalling erases the child's progress. Never hand over an
  APK built with `--unchecked`.
- Keep `allowBackup` off in the manifest: it would copy the child's data to
  Google.
