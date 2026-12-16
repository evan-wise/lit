# Lit

Learn to read. Have fun!

Lit teaches small children to read, from recognising letters to reading short
words. It works offline, has no ads, and keeps everything on the device.

**Status:** early version in the Book Street style, web only so far.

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

## Find your way around

| Path               | What is there                                                                             |
| ------------------ | ----------------------------------------------------------------------------------------- |
| `docs/BRIEF.md`    | What we are building                                                                      |
| `docs/research/`   | Evidence and decisions on teaching, scheduling, stories, speech, business and engineering |
| `design/`          | The chosen look, Book Street, and the candidates it came from                             |
| `crates/lit-core/` | Teaching logic: letters, scheduling, exercises, drawing recognition, stories              |
| `crates/lit-app/`  | The app                                                                                   |
| `scripts/check.sh` | Run before committing                                                                     |
| `scripts/e2e/`     | Plays the app in a real browser                                                           |
| `scripts/voice/`   | Records the app's voice, and makes the placeholder clips                                  |
