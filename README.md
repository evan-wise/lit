# Lit

Learn to read. Have fun!

Lit teaches small children to read, from recognising letters to reading short
stories. It works offline, has no ads, and keeps everything on the device.

**Status:** early version, for the web and Android. It has been tried on one
Android phone and in Chromium. iOS has not been built yet.

## Run it

You need Rust, the `wasm32-unknown-unknown` target, and the
[Dioxus command-line tool](https://dioxuslabs.com/learn/0.7/) version 0.7.10.

```sh
cd crates/lit-app
dx serve
```

The first time, the app asks a grown-up to set it up: who is at home, a PIN, and
the child's name and picture. The child then picks a favorite color.

The app allows three short sittings a day with an hour between them. To try more
at once, press the grown-ups' picture on the street and enter the PIN. **Time
limits** skips the break, **Progress** starts at a later stage, and **Stories**
opens every story. To go through setup again, clear the site's data in your
browser.

## Put it on an Android device

You need the Android SDK and NDK in `~/Android/Sdk` (or set `ANDROID_HOME`),
Java 21 (`mise install java@temurin-21`, or set `JAVA_HOME`), and
`rustup target add aarch64-linux-android`.

```sh
scripts/android.sh            # builds target/lit.apk
scripts/android.sh --install  # and loads it with adb
```

It is a test build for 64-bit ARM devices with Android 7 or newer. While the
device is plugged in, `chrome://inspect` on the computer shows the app's console.
Android System WebView must be version 105 or newer.

## Check your work

You need Node as well as Rust. Once:

```sh
npm install                      # also formats what you commit, from then on
npx playwright install chromium  # for the browser tests
```

`scripts/check.sh` checks formatting and lints, and runs the Rust tests. With
`--browser` it also builds the app and plays it in a browser. To run only some
browser tests on the app as last built: `npm test -- stories`. Set `SHOTS` to a
folder to save screenshots of every screen.

GitHub Actions runs the same checks on every pull request and push to `main`
(`.github/workflows/check.yml`).

## Find your way around

| Path                      | What is there                                                                             |
| ------------------------- | ----------------------------------------------------------------------------------------- |
| `docs/BRIEF.md`           | What we are building                                                                      |
| `docs/research/`          | Evidence and decisions on teaching, scheduling, stories, speech, business and engineering |
| `docs/design.md`          | The look, Book Street, and what each part of it means                                     |
| `crates/lit-core/`        | Teaching logic: letters, scheduling, exercises, drawing recognition, stories              |
| `crates/lit-app/`         | The app                                                                                   |
| `e2e/`                    | Plays the app in a real browser                                                           |
| `scripts/android.sh`      | Builds the Android app                                                                    |
| `scripts/check.sh`        | Run before committing: formatting, lints and tests                                        |
| `scripts/voice/`          | Makes the placeholder voice clips, and fetches ones recorded in the app                   |
