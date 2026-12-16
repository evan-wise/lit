# Speaking and listening, offline

## Recommendation

- **Speaking:** ship recorded audio clips inside the app. Do not depend on the
  device's own voice.
- **Listening:** do not let software decide whether a child said a letter
  correctly. Use a grown-up, or let the child hear the answer and compare.

## Why not the device's voice

The browser and phone speech features take ordinary text, not sounds. Ask for
"t" and you get the letter name "tee"; ask for "tuh" and you teach the extra
vowel that makes blending harder. Voices also differ between devices, and some
browsers have none installed.

The app needs only a few hundred clips for levels 1 to 4: 26 names, 26 sounds,
the word list, stretched words, and short instructions. That is a few megabytes
at most and works anywhere.

**The proof of concept uses generated placeholder clips**, made at development
time by `scripts/voice`:

- Names, words and prompts come from
  [Kokoro-82M](https://huggingface.co/hexgrad/Kokoro-82M). Its card lists an
  Apache 2.0 licence and permissively licensed training audio, including some CC
  BY sources that ask for attribution. That is the publisher's own statement,
  not an audit. [secondary]
- Single sounds and stretched words come from espeak-ng, which is robotic but
  exact. Kokoro failed here: asked for "s", it added a vowel on both sides.

Speech recognition transcribed 41 of the 43 words correctly (it misheard "bear"
and "igloo") and all the prompts. The single sounds were only checked on
spectrograms. **Nobody has listened to any of these clips yet.**

**Before release, record a person.** Isolated sounds are the core teaching
material, and generated ones are least reliable exactly there. A single studio
day with a speaker coached by a phonics teacher should cover it. Record sounds
without an added "uh": "t", not "tuh".

**Evan will record the voice.**
`cd scripts/voice && npm install && npm run record` opens a page that goes
through all 219 clips, with how to say each one. Clips go straight into the app,
and generated ones never replace them. Before release, have a phonics teacher
listen to the 26 sounds and the stretched words.

## Why not automatic marking

- A model tuned on child speech still reached 29% word error on a children's
  reading corpus, down from 62% untuned (Booth et al. 2020). [abstract]
- Fine-tuned Whisper models do better, around 9% word error, but on school-age
  children speaking in sentences.
  [[secondary]](https://arxiv.org/html/2309.07927v3)
- No source found reports accuracy for preschoolers saying single letters, which
  is the hardest case: one short sound, no context, immature speech.

Telling a child they are wrong when they are right is worse than not checking.

Privacy points the same way. By default, browser speech recognition may
[send audio to a server](https://developer.mozilla.org/en-US/docs/Web/API/SpeechRecognition)
[full], which would break both our offline promise and our privacy promise. A
newer `processLocally` option keeps it on the device but is not widely
supported.

## How the app listens

Evan decided in December 2026 that the device may listen, as long as a child is
never told they were wrong. It is off until a grown-up turns it on.

- **It can only say yes.** If it recognises the letter's name, the answer counts
  as right. Any other voice counts as practice (`Outcome::Tried`): the child
  hears the answer to compare, with no "yes" and no "no".
- **Practice moves the schedule on as if it were right.** Otherwise unjudged
  letters would pile up and block new ones. This adds some noise, which was
  accepted.
- **Letter sounds are never matched.** Recognisers know words, not "mmm".
- **It stays on the device.** Recognition is used only where the browser accepts
  [`processLocally`](https://developer.mozilla.org/en-US/docs/Web/API/SpeechRecognition/processLocally)
  [secondary]. Elsewhere the app only notices that someone spoke. Nothing is
  recorded.
- **Asking can crash.** Headless Chromium 160 crashes when asked whether
  on-device recognition is available, so the app asks only when a grown-up turns
  listening on, and never again if it crashed.

Not tested with a real recogniser, a real microphone or a real child.

## What could come later

On-device recognition as a _celebration trigger only_: if it hears the right
word, Wiz reacts; if it is unsure, nothing happens. It would never count against
the child. Test it with real children before shipping.
