# Speaking and listening, offline

## Recommendation

- **Speaking:** ship recorded audio clips inside the app. Do not depend on the
  device's own voice.
- **Listening:** software may say yes to a child, never no. A grown-up can turn
  on a speech model that runs on the device and knows letter names, but not
  letter sounds. See "Wiz's own speech model".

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
through all 220 clips, with how to say each one. Clips go straight into the app,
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
- **Letter sounds are never matched.** See below.
- **It stays on the device.** Sound is held in memory for a few seconds, looked
  at, and dropped. It is never saved or sent.

There are two ways for the app to recognize a letter's name:

1. **Wiz's own speech model**, which is part of the app.
2. **The browser's recogniser**, only where it accepts
   [`processLocally`](https://developer.mozilla.org/en-US/docs/Web/API/SpeechRecognition/processLocally)
   [secondary]. Elsewhere the app only notices that someone spoke. Headless
   Chromium 160 crashes when asked about this, so the app asks only when a
   grown-up turns it on, and never again if it crashed.

## Wiz's own speech model

Researched and measured in December 2026.

**Choice:** Vosk's small US English model (Kaldi, 2020), cut down to about 90
words, run as WebAssembly. The same files work on the web and in the Android
app's web view. They add 24 MB to the Android app (16 to 40 MB), or a 26 MB
download in a browser.

### Why this one

We always know what the child should say, so the question is only "did they
plausibly say this?" Vosk works with sounds and a word list, so it can be made
to choose between letter names, other likely words, and "something else". The
newer models write down whatever sentence seems likely, which goes wrong on a
single short word.

| Model                             |      Size | Licence                                           | Verdict                                   |
| --------------------------------- | --------: | ------------------------------------------------- | ----------------------------------------- |
| Vosk small US English 0.15        | 23 MB cut | Apache 2.0 [[full]][vosk]                         | Chosen                                    |
| Moonshine tiny, quantized, 2026   |     44 MB | MIT [full]                                        | Too weak on single words (below)          |
| Zipformer small, LibriSpeech      |     29 MB | Apache 2.0 [[full]][zip]                          | Scored 24 known words worse than Vosk did |
| sherpa-onnx keyword spotter, 3.3M |      5 MB | Apache 2.0, but trained on GigaSpeech [secondary] | Not measured: data licence, see below     |
| NeMo Conformer CTC small          |     46 MB | CC BY 4.0 [[full]][nemo]                          | Not measured: same design as Zipformer    |
| Whisper tiny.en                   |    150 MB | Apache 2.0 [[full]][whisper]                      | Not measured: size, and as Moonshine      |
| wav2vec2 phoneme models           |  120 MB + | Apache 2.0 or AGPL [secondary]                    | Not measured: size                        |

Sizes are of the files themselves. The GigaSpeech audio is offered for
non-commercial research, and whether a model trained on it may be sold is not
settled [secondary], so a company should not build on it. Vosk does not say what
its small model was trained on.

[vosk]: https://alphacephei.com/vosk/models
[zip]:
  https://huggingface.co/csukuangfj/sherpa-onnx-zipformer-small-en-2023-06-26
[nemo]: https://huggingface.co/nvidia/stt_en_conformer_ctc_small
[whisper]: https://huggingface.co/openai/whisper-tiny.en

Adult recordings of "bed", "cat" and "dog" made on ordinary microphones (621
clips, test part of Google's
[Speech Commands](https://arxiv.org/abs/1804.03209), CC BY 4.0) show the
difference. Vosk, choosing between the app's 24 words, got 94%, 93% and 97%
right. Moonshine, writing down what it heard, got 30%, 58% and 65%.

### What was measured

Letter names, with the shipped files in Chromium. "Right" is how often the
letter said was accepted. "Wrong" is how often any one other letter would have
been.

| What was played                           |     Clips | Right |            Wrong |
| ----------------------------------------- | --------: | ----: | ---------------: |
| 27 generated adult voices                 |       378 |   98% |             0.4% |
| The same, raised and sped up by 1.25      |       378 |   97% |             0.4% |
| The same by 1.45, about a small child's   |       378 |   94% |             1.1% |
| The app's own 26 clips                    |        26 |  100% |             0.3% |
| Real people saying 10 other words         |     1,000 |       | 0.7% (see below) |
| Dishes, tap, exercise bike, hiss, silence | 132 × 3 s |       |               0% |

- **Trying three speeds matters.** Slowing the sound by 1.15 and 1.3 brings a
  high voice nearer to the adults the model knows. Without it the 1.45 row falls
  to 61%.
- **Wrong answers that get a yes sound alike:** "a" for "o", "r" for "i", "m"
  for "n", "s" for "f". "House" and "up" were taken for "o" half the time.
- **Listing other words matters.** Before picture names and common replies were
  added, "cat" was accepted as "k" 72% of the time. Now it is 2%.

Real children, as a check on the engine rather than on letter names: 1,311 short
words cut from sentences read aloud by 47 children aged 6 and 7
([speechocean762](https://www.openslr.org/101/), CC BY 4.0, Mandarin speakers
learning English). Choosing between 60 words, Vosk accepted the right one 85% of
the time and any one wrong word 0.8%, about the same as for adults in the same
set (81% and 1%). Words that Vosk could not line up with the sentence were left
out, which flatters it.

Words, for "read this word out loud". Any of the app's 24 words counts as a
wrong answer for the other 23.

| What was played                                     | Clips | Right | Wrong |
| --------------------------------------------------- | ----: | ----: | ----: |
| 27 generated adult voices                           |   648 |   99% |  0.5% |
| The same by 1.45, about a small child's             |   648 |   99% |  1.5% |
| Real adults saying "bed", "cat" and "dog"           |   621 |   93% |       |
| The same by 1.45                                    |   621 |   91% |       |
| Our clips: each sound, with gaps, and then the word |    24 |  100% |  1.8% |
| Our clips: each sound, with gaps, and no word       |    24 |    4% |  1.5% |

- **Vowels are the weak spot.** At a child's pitch, "mop" was also taken for
  "map" 52% of the time, "sun" for "fan" 44% and "bed" for "bat" 33%. A child
  who misreads the vowel may sometimes be told yes.
- **Children pause between sounds**, so Wiz waits 1.6 seconds for more of a
  word, and 0.7 for a letter.

### What this does not show

- **No child under 6, and no child saying letter names, has been tested.** No
  such recordings could be had without signing up, and the one promising set (11
  five-year-olds, on Zenodo) refused our network. Generated voices are clear and
  steady; small children are not. Expect clearly fewer right answers accepted
  than the table says.
- Speed on a phone. On a desktop, each of the three tries takes about a tenth of
  the length of the recording.

### Letter sounds

Still not matched. A system built for the purpose and trained on recordings of
kindergarten to second-grade children agreed with human judges 85% of the time
on letter sounds and 90% on names, where humans agreed with each other 95%
([Black and others](https://www.isi.edu/results/publications/17448/automatically-assessing-the-abcs-verification-of-childrens-spoken-letter-names-and-letter-sounds/))
[abstract]. So it can be done, but it took children's recordings. Our model's
dictionary has words, not bare sounds, and the only letter sounds we have to
test with are 26 robotic clips. Recordings of children, made with their parents'
consent, would be needed first.

### Upkeep

- `scripts/ear/build.mjs` makes the files from two downloads, each checked
  against a known SHA-256. `check.sh` and `android.sh` run it, and the build
  stops with advice if the files are missing.
- The engine is
  [lichess's build of vosk-browser](https://github.com/lichess-org/vosk-browser)
  [full], Apache 2.0. Keep our own copy of both downloads before release, in
  case they disappear.
- Apache 2.0 asks us to pass on the licence text, so the app needs a page of
  licences before release.

## What could come later

- Trying it with real children, which should come before release.
