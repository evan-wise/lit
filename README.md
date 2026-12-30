# Lit

Learn to read. Have fun!

Lit teaches children aged about 3 to 6 to read, from recognising letters to
reading short stories. It is made for a child and a grown-up to use together. It
works offline, has no ads or accounts, and keeps everything on the device.

**Status:** early version, for the web and Android. It has been tried on one
Android phone and in Chromium. iOS has not been built yet.

- [Run it](#run-it)
- [Check your work](#check-your-work)
- [Find your way around](#find-your-way-around)
- [Common changes](#common-changes)
- [Put it on an Android device](#put-it-on-an-android-device)

## Run it

You need [Rust](https://rustup.rs) and the
[Dioxus command-line tool](https://dioxuslabs.com/learn/0.7/), `dx`. Its version
must match the `dioxus` library, now 0.7.10.

```sh
rustup target add wasm32-unknown-unknown
cd crates/lit-app
dx serve
```

The first time, the app asks a grown-up to set it up: who is at home, a PIN, and
the child's name and picture. The child then picks a favourite colour. To go
through setup again, clear the site's data in your browser.

### Skip ahead while testing

The app allows three sittings a day, with an hour between them. To get past
that, press the grown-ups' picture on the street and enter the PIN:

- **Time limits** skips the break.
- **Progress** starts at a later stage.
- **Stories** opens every story.

## Check your work

You need Node as well as Rust. Once:

```sh
npm install                      # also formats what you commit, from then on
npx playwright install chromium  # for the browser tests
```

Then:

```sh
scripts/check.sh            # formatting, lints and Rust tests: before every commit
scripts/check.sh --browser  # the same, then builds the app and plays it in a browser
npm test -- stories         # only some browser tests, on the app as last built
```

### See how it looks

```sh
npm run look                       # every screen, on one sheet, in seconds
npm run look -- home letters       # only these; --list names them all
npm run look -- home --watch       # again whenever a style or drawing changes
npm run look -- right-bus --film   # how it moves, as a strip of moments
npm run look -- home --with a.css --with b.css   # variants, side by side
```

Styles and drawings are read from disk, so changing them needs no build. After
changing Rust, build first, or add `--rust`. The sheet is
`target/look/sheet.png`. `scripts/look/look.mjs` lists the other options.

### On GitHub

GitHub Actions runs the same checks on every pull request and push to `main`.
Changes to `main` need a pull request that passes them and that the owner
approves. What passes on `main` is published to
<https://evan-wise.github.io/lit/>, a trial address: see
[docs/migration.md](docs/migration.md) before changing it.

What is left to do is in the [issues](https://github.com/evan-wise/lit/issues),
labelled `Human` or `Agent` for who each is for. They are public, so keep
personal details out.

The rules for `main` are in `.github/rulesets/`: GitHub does not read that
folder, so import a file again in the repository's settings after changing it.

## Find your way around

The code has two parts. `lit-core` decides what to teach and when, and knows
nothing about screens, clocks or storage, so its tests can play through whole
weeks in moments. `lit-app` is everything the child sees, hears and touches.

| Path                   | What is there                                                                |
| ---------------------- | ---------------------------------------------------------------------------- |
| `crates/lit-core/`     | Teaching logic: letters, scheduling, exercises, drawing recognition, stories |
| `crates/lit-app/`      | The app: screens, pictures, sound, saving, and the Android files             |
| `e2e/`                 | Browser tests, which play the built app                                      |
| `scripts/`             | The checks and the Android build                                             |
| `scripts/voice/`       | Makes the placeholder voice clips, and fetches ones recorded in the app      |
| `docs/BRIEF.md`        | What we are building                                                         |
| `docs/design.md`       | The look, Book Street, and what each part of it means                        |
| `docs/migration.md`    | How to change web address or Android key without losing progress             |
| `docs/research/`       | The evidence behind the teaching, and other decisions                        |
| [AGENTS.md](AGENTS.md) | Rules and traps, for people as much as for coding agents                     |

Read `AGENTS.md` before your first change. Some of its rules protect the
progress of children who already use Lit.

## Common changes

**Add a word.** Add it to `words.rs` in `lit-core`, draw it in
`crates/lit-app/assets/pictures.svg`, and make its voice clips.

**Add a story.** Write it in `stories.rs` in `lit-core`, using words a child can
sound out. Give every page a scene in `scenes.rs` in `lit-app`, and make its
voice clips.

**Make voice clips.** This makes only the ones that are missing. It needs
[uv](https://docs.astral.sh/uv/) and ffmpeg and, the first time, downloads about
15 GB. Everything runs on your computer.

```sh
cd scripts/voice
npm install
npm run generate -- --missing
```

The tests notice a missing picture, scene or clip.

**Change what is saved.** Older saves must still load. One that does not is
treated as missing, and the child starts again from nothing.

## Put it on an Android device

You need:

- the Android SDK and NDK in `~/Android/Sdk` (or set `ANDROID_HOME`)
- Java 21: `mise install java@temurin-21` (or set `JAVA_HOME`)
- the Rust target: `rustup target add aarch64-linux-android`
- this computer's private build settings, in `~/.config/lit/android.env`

```sh
scripts/android.sh            # builds target/lit.apk
scripts/android.sh --install  # and loads it with adb
```

**Do not uninstall Lit to get past an error when updating.** That erases the
child's progress.

The result is a test build for 64-bit ARM devices with Android 7 or newer, and
Android System WebView 105 or newer. While the device is plugged in,
`chrome://inspect` on the computer shows the app's console.
