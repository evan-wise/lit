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

The app allows three short sittings a day with an hour between them. To try more at
once, open **Grown-ups**, where you can skip the break or start at a later stage.

## Find your way around

| Path | What is there |
| --- | --- |
| `docs/BRIEF.md` | What we are building |
| `docs/research/` | Evidence and decisions on teaching, scheduling, stories, speech, business and engineering |
| `design/` | The chosen look, Book Street, and the candidates it came from |
| `crates/lit-core/` | Teaching logic: letters, scheduling, exercises, drawing recognition, stories |
| `crates/lit-app/` | The app |
| `scripts/check.sh` | Run before committing |
| `scripts/e2e/` | Plays the app in a real browser |
| `scripts/voice/` | Records the app's voice, and makes the placeholder clips |
