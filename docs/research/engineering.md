# Working in Rust, Dioxus and Claude Code

## Rust

- **Keep the teaching logic free of any interface.** `lit-core` holds letters,
  scheduling, exercises and drawing recognition, with no Dioxus, clock or
  storage. It is tested natively in milliseconds. The app passes in the time and
  a random seed, so every session can be replayed.
- **Let types carry the rules.** Use enums for exercise kinds and outcomes so
  that adding one makes the compiler list every place to update.
- **No `unsafe`**, and Clippy warnings fail the check.
- **Few dependencies**, with the lockfile committed. Each one is download size
  for a family on a slow connection.
- **Saved progress carries a version number** from day one. Children's progress
  must survive updates.

The
[Rust API guidelines](https://rust-lang.github.io/api-guidelines/checklist.html)
are the naming reference.

## Dioxus

Current stable versions are 0.7.10 for the library and 0.7.12 for the
command-line tool. The tool complains unless the two match, so use 0.7.10 for
both. Version 0.8 is in alpha, so the project stays on 0.7.

- Mobile apps are drawn by the platform's web view, so SVG and CSS carry over
  from web to iOS and Android.
  [[full]](https://dioxuslabs.com/learn/0.7/guides/platforms/mobile)
- Refer to bundled files with `asset!`, with paths relative to the package.
  [[full]](https://dioxuslabs.com/learn/0.7/essentials/ui/assets)
- Use signals for state, and keep components small.
- Anything that touches the browser or device (sound, microphone, storage,
  clock) sits in one `platform` module. It works through the web view, so the
  same code serves the web and Android.

**Offline on the web** needs a service worker, which Dioxus does not generate.
Ours is `crates/lit-app/public/offline.js`. Installed mobile apps are offline
already, since everything is in the bundle.

**Mobile needs extra tools.** Android needs its SDK, NDK and Java, but not
Android Studio; the README has the steps. iOS needs a Mac with Xcode, so it has
not been built.

## Claude Code

From the
[official best practices](https://code.claude.com/docs/en/best-practices)
[full]:

| Advice                                            | What we do                                                                                         |
| ------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| Write down only what cannot be read from the code | `AGENTS.md` holds commands, decisions and traps; `CLAUDE.md` imports it                            |
| Give Claude a check that passes or fails          | `scripts/check.sh` runs formatting, lints and tests; `--browser` also builds and plays the web app |
| Enforce rules that have no exceptions             | Use a hook or deny rule, not a sentence in `AGENTS.md`                                             |
| Ask for evidence, not claims                      | Expect command output or a screenshot                                                              |
| Put procedures in skills                          | None yet                                                                                           |

**Worth adding when you are ready:** a `Stop` hook, so Claude cannot finish
while the check fails. It is not switched on, because it would change how your
own sessions behave. Put this in `.claude/settings.json`:

```json
{
  "hooks": {
    "Stop": [
      {
        "hooks": [
          { "type": "command", "command": "scripts/check.sh 1>&2 || exit 2" }
        ]
      }
    ]
  }
}
```
