# Speaking and listening, offline

## Recommendation

- **Speaking:** ship recorded audio clips inside the app. Do not depend on the
  device's own voice.
- **Listening:** leave it to the grown-up beside the child. A speech model on
  the device was built, tried and removed. See "What we tried".

## Why not the device's voice

The browser and phone speech features take ordinary text, not sounds. Ask for
"t" and you get the letter name "tee"; ask for "tuh" and you teach the extra
vowel that makes blending harder. Voices also differ between devices, and some
browsers have none installed.

The app needs only a few hundred clips for levels 1 to 4: 26 names, 26 sounds,
the word list, stretched words, and short instructions. That is a few megabytes
at most and works anywhere.

**The proof of concept used generated placeholder clips**, until those under
"Better voices, for free" replaced them:

- Names, words and prompts came from
  [Kokoro-82M](https://huggingface.co/hexgrad/Kokoro-82M). Its card lists an
  Apache 2.0 licence and permissively licensed training audio, including some CC
  BY sources that ask for attribution. That is the publisher's own statement,
  not an audit. [secondary]
- Single sounds and stretched words came from espeak-ng, which is robotic but
  exact. Kokoro failed here: asked for "s", it added a vowel on both sides.

The clips added on 25 December 2026, for the letter teams, little words and four
more stories, were checked the same way. Every sentence was understood, and
every word but "chick" (heard as "check").

Of the first clips, speech recognition transcribed 41 of the 43 words correctly
(it misheard "bear" and "igloo") and all the prompts. The single sounds were
only checked on spectrograms.

**Before release, record a person.** Isolated sounds are the core teaching
material, and generated ones are least reliable exactly there. A single studio
day with a speaker coached by a phonics teacher should cover it. Record sounds
without an added "uh": "t", not "tuh".

**Evan will record the voice, in the app itself.** "Wiz's voice" on the
grown-ups' page goes through all 319 clips, with how to say each one, and Wiz
uses each recording from then on. Any parent can do the same. Recordings stay in
the device's own database. `cd scripts/voice && npm install && npm run pull`
fetches them from a plugged-in phone and makes them the built-in voice, and
generated clips never replace them. Before release, have a phonics teacher
listen to the 26 sounds and the stretched words.

## Better voices, for free

Looked into on 29 December 2026, as the robot voice for sounds is the weakest
part.

- **Recordings of single sounds:** none found that we may use. One set was for
  non-commercial use only, one site says "All Rights Reserved", and others state
  no licence. [secondary]
- **Voices for words and stories** whose model pages state a licence that allows
  selling: [Kokoro](https://huggingface.co/hexgrad/Kokoro-82M) (Apache 2.0),
  [Qwen3-TTS](https://huggingface.co/Qwen/Qwen3-TTS-12Hz-1.7B-VoiceDesign)
  (Apache 2.0), which makes a voice from a description, and
  [Chatterbox](https://huggingface.co/ResembleAI/chatterbox) (MIT). [secondary]
- **Sounds and slow words from Kokoro.** It decides how long each sound lasts
  before speaking, so where each one begins is known. Asking it for very long
  sounds made one word into several syllables. What worked was to let it speak
  almost normally, then stretch the sounds that can be held with the WORLD
  vocoder. Its stress mark carries the start of a vowel, so cut vowels from
  there. A model that writes down sounds heard "sat" and "dog" in these, and not
  in the robot's. For sounds on their own that model is no judge: a person has
  to listen.

Evan compared six voices by ear and chose "Teacher", which Qwen3-TTS made from a
description of a warm teacher reading aloud. Evan found the new sounds far
better than the robot's, but some too short, so those now last longer.

How the clips are made (`scripts/voice/generate.mjs`):

- **One person throughout.** A description gives a slightly different voice each
  time, so one sample of Teacher is kept (`teacher.flac`) and
  [Qwen3-TTS Base](https://huggingface.co/Qwen/Qwen3-TTS-12Hz-1.7B-Base) (Apache
  2.0) copies it. [secondary]
- **Sounds in the same voice.** Qwen cannot be told which sounds to make, so
  Kokoro says those, and Chatterbox changes its voice to Teacher's. In 35 clips
  the change moved nothing by more than about 10 ms, so the cuts still fit.
  Chatterbox puts an inaudible watermark in what it makes.
- **Only breath stays Kokoro's.** Changing the voice made "s", "sh" and the like
  too faint to hear in slow words. They have no voice in them, so they come from
  Kokoro's audio, made louder.
- **Kokoro's timings run about 55 ms late.** Cut where it says, "s" ended in the
  start of the next vowel: "suh".
- **Breath is cut where the voice starts, as measured.** Even with that put
  right, Evan heard "f" as "v": 40% of the clip was the start of the vowel, and
  "f" with voice is "v".
- **"b", "d" and "g" last in the hum before they pop.** Evan found them both too
  short and with too much vowel. Once popped they cannot be held without "uh",
  so the closed-mouth hum lasts about 0.25 seconds and the vowel about 0.05.
- **A last "g" keeps its voice while the mouth is closed.** Evan heard "k" at
  the end of "mug": the "g" ended in a long puff of breath. It is now hummed for
  0.14 seconds and the puff is short.
- **"q" is a "k" and then a clear "w".** In "quit" the "w" is half breath, and
  then half vowel. So it comes from "web".
- **A short "i" is moved to where Teacher's is.** Evan heard "eh", and "wez" for
  "wiz". In words Teacher says whole, such as "hid", it is strongest near 600
  and 2700 Hz. Kokoro's in her voice was held near 900 and 2400, and her "e" is
  near 1100 and 2300. It is now near 730 and 2630 in the sound itself.
- **Checked by a listener.** Whisper writes down every sentence and word, and
  any it mishears are said again. All 107 words in the finished files were heard
  as the right word. It cannot judge sounds, slow words or letter names, so for
  those a person has to listen.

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

## What we tried

In December 2026 the app could listen on the device, to say yes but never no. It
used Vosk's small US English model (Kaldi, 2020), cut down to about 90 words,
which added 24 MB to the Android app. Evan tried it on a phone with a child: it
recognised answers, but the wait after speaking was too long for a small child.
Lit is also meant to be used together with a grown-up, who judges better. So all
of it was removed. The code is in git at `7637fe0`.

What is worth knowing if this comes up again:

- **Accuracy was not the problem.** With generated voices raised to about a
  small child's pitch, it accepted 94% of right letter names and 1% of wrong
  ones, and 99% and 1.5% for our 24 words. Real adults saying "bed", "cat" and
  "dog" got 93%. No child under 6 was measured.
- **A short word list matters more than a newer model.** Moonshine tiny, which
  writes down whatever it hears, got 30 to 65% on the same three words.
- **Letter sounds were never attempted.** A system trained on recordings of
  kindergarten to second-grade children agreed with human judges 85% of the time
  on sounds
  ([Black and others](https://www.isi.edu/results/publications/17448/automatically-assessing-the-abcs-verification-of-childrens-spoken-letter-names-and-letter-sounds/))
  [abstract]. Ours had no such recordings to learn from.
- **Models trained on GigaSpeech** are best avoided: the audio is offered for
  non-commercial research only [secondary].
