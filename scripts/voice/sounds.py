# /// script
# requires-python = "==3.12.*"
# dependencies = ["kokoro>=0.9.4", "pyworld", "setuptools<80", "pip", "soundfile", "torch==2.8.0", "transformers<5"]
# [[tool.uv.index]]
# url = "https://download.pytorch.org/whl/cpu"
# name = "torch"
# explicit = true
# [tool.uv.sources]
# torch = { index = "torch" }
# ///
"""Single sounds, slow words and letter names, exactly as they should be said:

sounds.py speak jobs.json folder    says each inside a sentence, with Kokoro
sounds.py cut folder voiced out     cuts it out of the same audio in Teacher's voice

Kokoro takes phonemes and decides how long each lasts before it speaks, so where each
begins is known. Converting the voice in between (`convert.py`) does not move them.
"""

import json
import sys
from pathlib import Path

import numpy as np
import soundfile as sf

RATE = 24000
FRAME = 600  # Kokoro counts time in these, 40 to a second.
# Each sound is heard this much before Kokoro says it begins. Without this, a cut
# "s" ends in the start of the next vowel: "suh".
EARLY = int(0.055 * RATE)
VOWELS = "æɛɪɑʌ"
BREATH = "fsʃθhptkʧ"  # Only breath, with no voice in it.
HOLD = VOWELS + "fvszʃθmnlɹ"
SOUNDS = {
    "a": "æ", "b": "b", "c": "k", "d": "d", "e": "ɛ", "f": "f", "g": "ɡ", "h": "h", "i": "ɪ",
    "j": "ʤ", "k": "k", "l": "l", "m": "m", "n": "n", "o": "ɑ", "p": "p", "q": "kw", "r": "ɹ",
    "s": "s", "t": "t", "u": "ʌ", "v": "v", "w": "w", "x": "ks", "y": "j", "z": "z", "sh": "ʃ",
    "ch": "ʧ", "th": "θ", "ck": "k",
}  # fmt: skip
# A word with each sound in it: at the start, but in the middle for vowels, and last for x.
# "q" has a clear "w" of its own, as the one after "k" is half breath and half vowel.
# A vowel comes before "b", "d" and "g", so that the voice is already going when they pop.
WITHIN = {
    "a": "mˈæt", "b": "əbˈʌs", "c": "kˈæt", "d": "ədˈʌk", "e": "bˈɛd", "f": "fˈæn", "g": "əɡˈʌm",
    "h": "hˈæt", "i": "hˈɪd", "j": "ʤˈɛt", "k": "kˈi", "l": "lˈɑɡ", "m": "mˈæn", "n": "nˈʌt",
    "o": "hˈɑt", "p": "pˈɪn", "q": "kwˈɪt wˈɛb", "r": "ɹˈæt", "s": "sˈʌn", "t": "tˈɑp", "u": "bˈʌs",
    "v": "vˈæn", "w": "wˈɛb", "x": "fˈɑks", "y": "jˈɑɹn", "z": "zˈu", "sh": "ʃˈɪp",
    "ch": "ʧˈɪn", "th": "θˈɪn", "ck": "kˈæt",
}  # fmt: skip
# How long the sounds that cannot be held for long last. Any shorter, and Evan found
# them over before he had heard them.
BRIEF = {
    "t": 0.2, "p": 0.2, "k": 0.2, "c": 0.2, "ck": 0.2, "ch": 0.32, "h": 0.5, "j": 0.28,
    "w": 0.6, "y": 0.4, "q": 0.5, "x": 0.5,
}  # fmt: skip
NAMES = {
    "a": "ˈA", "b": "bˈi", "c": "sˈi", "d": "dˈi", "e": "ˈi", "f": "ˈɛf", "g": "ʤˈi",
    "h": "ˈAʧ", "i": "ˈI", "j": "ʤˈA", "k": "kˈA", "l": "ˈɛl", "m": "ˈɛm", "n": "ˈɛn",
    "o": "ˈO", "p": "pˈi", "q": "kjˈu", "r": "ˈɑɹ", "s": "ˈɛs", "t": "tˈi", "u": "jˈu",
    "v": "vˈi", "w": "dˈʌbᵊljˌu", "x": "ˈɛks", "y": "wˈI", "z": "zˈi",
}  # fmt: skip
HISS = -7  # Decibels. Evan found "z" too sharp without this.
LEAD = "lˈɪsən kˈɛɹfəli. "


def phonemes(kind, text):
    """What to say. Any other kind of job gives its phonemes itself."""
    if kind == "slow":
        return "".join("ˈ" + SOUNDS[s] if s in "aeiou" else SOUNDS[s] for s in text.split(" - "))
    return {"sound": WITHIN, "name": NAMES}.get(kind, {}).get(text, text)


def speak(jobs, out):
    import torch
    from kokoro import KPipeline

    torch.set_num_threads(8)
    pipe = KPipeline(lang_code="a", repo_id="hexgrad/Kokoro-82M")
    model, pack = pipe.model, pipe.load_voice("af_heart")
    places = {}
    for name, (kind, text) in jobs.items():
        # An ordinary word is looked up, and its last mark is the full stop.
        word = pipe.g2p(text)[0].strip() if kind == "word" else phonemes(kind, text)
        said, first = LEAD + word + ".", len(LEAD)
        ref = pack[len(said) - 1]
        ids = torch.LongTensor([[0, *[model.vocab[c] for c in said], 0]])
        n = ids.shape[1]
        length, mask = torch.LongTensor([n]), torch.zeros(1, n, dtype=torch.bool)
        with torch.no_grad():
            encoded = model.bert_encoder(model.bert(ids, attention_mask=(~mask).int()))
            style = ref[:, 128:]
            d = model.predictor.text_encoder(encoded.transpose(-1, -2), style, length, mask)
            x, _ = model.predictor.lstm(d)
            frames = torch.sigmoid(model.predictor.duration_proj(x)).sum(-1) / 0.85
            frames = frames.round().clamp(min=1).long().squeeze(0)
            if kind in ("sound", "slow"):
                # A little slower. Much more than this, and one word becomes several.
                for i, c in enumerate(word, first + 1):
                    if c in HOLD:
                        frames[i] = frames[i].clamp(6, 9)
                    elif c in "hwjʧʤ":
                        frames[i] = frames[i].clamp(min=4)
            at = torch.repeat_interleave(torch.arange(n), frames)
            align = torch.zeros((1, n, len(at)))
            align[0, at, torch.arange(len(at))] = 1
            pitch, energy = model.predictor.F0Ntrain(d.transpose(-1, -2) @ align, style)
            text_at = model.text_encoder(ids, length, mask) @ align
            audio = model.decoder(text_at, pitch, energy, ref[:, :128]).squeeze().numpy()
        sf.write(out / f"{name}.wav", audio, RATE)
        starts = np.concatenate([[0], np.cumsum(frames.numpy())])[1:] * FRAME
        places[name] = [kind, text, word, [int(s) for s in starts]]
    (out / "places.json").write_text(json.dumps(places))


def settle(plain, word, at):
    """Moves the edges of what is only breath to where the voice really stops and
    starts. By Kokoro's timings an "f" ends in the next vowel, and then it is a "v"."""
    step, size = RATE // 200, RATE // 50
    hertz = np.fft.rfftfreq(size, 1 / RATE)
    at = list(at)
    for i, c in enumerate(word):
        if c not in BREATH:
            continue
        begins = range(at[i], at[i + 1], step)
        frames = np.array([plain[b : b + size] * np.hanning(size) for b in begins])
        power = np.abs(np.fft.rfft(frames)) ** 2
        # Voice is nearly all low. Silence, before a "t" pops, is not voice.
        low = power[:, (hertz > 70) & (hertz < 700)].sum(1)
        voiced = (low > 0.3 * power[:, hertz > 70].sum(1)) & (low > 0.003 * low_peak(plain, hertz, size))
        runs, start = [], None
        for k, v in enumerate([*voiced, True]):
            if v and start is not None:
                runs.append((k - start, start, k))
                start = None
            elif not v and start is None:
                start = k
        if not runs:
            print(f"no breath found for {c} in {word}")
            continue
        _, first, last = max(runs)
        at[i] = begins[first] + (size // 2 if first else 0)
        if last < len(begins):
            at[i + 1] = max(at[i] + step, begins[last])
    return at


def low_peak(plain, hertz, size):
    """How strong the low part of the loudest vowel is."""
    frames = plain[: len(plain) // size * size].reshape(-1, size) * np.hanning(size)
    power = np.abs(np.fft.rfft(frames)) ** 2
    return power[:, (hertz > 70) & (hertz < 700)].sum(1).max()


def closer(shape, times, spans):
    """Keeps a short "i" from drifting to "e", as Kokoro's does. When Teacher says "big"
    or "hid", the vowel is strongest near 600 and 2700 Hz, where Kokoro's in her voice
    is near 830 and 2530. So those are moved, and what lies between moves with them."""
    hertz = np.linspace(0, RATE / 2, shape.shape[1])
    source = np.interp(hertz, [0, 200, 600, 2700, 4200, RATE / 2], [0, 200, 830, 2530, 4100, RATE / 2])
    shape = shape.copy()
    for start, end in spans:
        for t in np.flatnonzero((times >= start / RATE) & (times <= end / RATE)):
            shape[t] = np.exp(np.interp(source, hertz, np.log(shape[t])))
    return shape


def stretch(audio, parts, breath_only=(), hummed=(), short_i=(), hiss=False):
    """Lasts as long as `parts` say: from, to, for how long, and which stretch of it to
    hold (as shares of it, or none to leave it be). Time bends along one curve, so
    there are no joins. What is `hummed` has a voice, however faint. With `hiss`, all
    that is high is only breath, as in "z"."""
    import pyworld as pw

    x = audio.astype(np.float64)
    pitch, times = pw.harvest(x, RATE, f0_floor=80, f0_ceil=500)
    # Noise can look like a voice, and would be given one.
    for start, end in breath_only:
        pitch[(times >= start / RATE) & (times <= end / RATE)] = 0
    for start, end in hummed:
        inside = (times >= start / RATE) & (times <= end / RATE)
        known = pitch > 0
        pitch[inside] = np.interp(times[inside], times[known], pitch[known])
    shape, breath = pw.cheaptrick(x, pitch, times, RATE), pw.d4c(x, pitch, times, RATE)
    shape = closer(shape, times, short_i)
    if hiss:
        hertz = np.linspace(0, RATE / 2, breath.shape[1])
        breath = np.maximum(breath, np.interp(hertz, [1500, 3000], [0, 1]))
        shape = shape * 10 ** (HISS / 10 * np.interp(hertz, [1500, 3000], [0, 1]))
    was, now = [parts[0][0] / RATE], [0.0]
    for start, end, secs, held in parts:
        start, end = start / RATE, end / RATE
        extra = secs - (end - start)
        if held and extra > 0:
            for share, more in zip(held, (0, extra), strict=True):
                spot = start + (end - start) * share
                now.append(now[-1] + spot - was[-1] + more)
                was.append(spot)
        now.append(now[-1] + end - was[-1])
        was.append(end)
    at = np.interp(np.arange(0, now[-1], 0.005), now, was) / 0.005
    at = np.clip(at, 0, len(pitch) - 1.001)
    i = at.astype(int)
    w = (at - i)[:, None]
    both = (pitch[i] > 0) & (pitch[i + 1] > 0)
    blend = pitch[i] * (1 - w[:, 0]) + pitch[i + 1] * w[:, 0]
    pitch = np.where(both, blend, pitch[np.round(at).astype(int)])
    shape = np.exp(np.log(shape[i]) * (1 - w) + np.log(shape[i + 1]) * w)
    breath = breath[i] * (1 - w) + breath[i + 1] * w
    return pw.synthesize(pitch, shape.copy(order="C"), breath.copy(order="C"), RATE)


def fade(audio, up, down):
    audio, up, down = audio.copy(), int(up * RATE), int(down * RATE)
    audio[:up] *= np.linspace(0, 1, up)
    audio[-down:] *= np.linspace(1, 0, down) ** 1.5
    return audio


def closing(audio, start, end):
    """Where the mouth closes for a "b", "d" or "g", and where it pops."""
    step = RATE // 200
    hertz = np.fft.rfftfreq(2 * step, 1 / RATE)
    begins = range(start - 6 * step, min(end + 14 * step, len(audio) - 2 * step), step)
    power = np.abs(np.fft.rfft([audio[b : b + 2 * step] * np.hanning(2 * step) for b in begins])) ** 2
    high = np.log10(power[:, hertz > 2500].sum(1) + 1e-9)
    low = np.log10(power[:, (hertz > 70) & (hertz < 900)].sum(1) + 1e-9)
    at = 6 + int(np.argmax(np.diff(high[6:]))) + 1
    # Back to where the mouth closed: before that is another vowel.
    shut = at - 2
    while shut > max(0, at - 16) and low[shut - 1] < low.max() - 2:
        shut -= 1
    return begins[shut], begins[at]


def steady(audio, hum, pop, loud):
    """The hum fades as the mouth stays closed. Held, it should be steady."""
    step, size = RATE // 200, RATE // 100
    level = np.sqrt(np.convolve(audio**2, np.ones(size) / size, "same")) + 1e-6
    gain = np.ones(len(audio))
    gain[hum : pop - step] = np.clip(loud / level[hum : pop - step], 0.1, 60)
    return audio * np.convolve(gain, np.ones(step) / step, "same")


def popped(audio, start, end):
    """A "b", "d" or "g". It cannot be held once it has popped, or it is "buh". So the hum
    before it is what lasts, loud enough for a phone, and then only a trace of a vowel."""
    hum, pop = closing(audio, start, end)
    last = pop + int(0.05 * RATE)
    audio = steady(audio, hum, pop, 0.35 * np.sqrt(np.mean(audio[pop:last] ** 2)))
    parts = [(hum, pop, 0.26, (0.2, 0.7)), (pop, last, 0, None)]
    return fade(stretch(audio, parts, hummed=[(hum, pop)]), 0.04, 0.035)


def sound(audio, text, word, at):
    want = SOUNDS[text]
    quiet = breaths(word, at)
    k = word.rindex(want) if text == "x" else word.index(want)
    start, end = at[k], at[k + len(want)]
    if want in VOWELS:
        # A vowel begins at its stress mark, and is clear until about halfway.
        start = at[k - 1]
        long = end - start
        held = [(start + long // 10, start + long * 6 // 10, 0.8, (0.2, 0.8))]
        return fade(stretch(audio, held, quiet, short_i=short_is(word, at)), 0.03, 0.15)
    if text in "bdg":
        return popped(audio, start, end)
    if text == "x":
        # Not the end of the vowel before it: only the pop of the "k".
        start = max(start, at[k + 1] - int(0.07 * RATE))
        return fade(stretch(audio, [(start, at[k + 1], 0, None), (at[k + 1], end, 0.42, (0.3, 0.7))], quiet), 0.004, 0.1)
    if text == "q":
        pop = fade(audio[start : at[k + 1]], 0.004, 0.01)
        k = word.rindex("w")
        glide = fade(stretch(audio, [(at[k], at[k + 1], BRIEF[text], (0.5, 0.85))]), 0.015, 0.2)
        pop *= 0.5 * np.abs(glide).max() / np.abs(pop).max()
        return np.concatenate([pop, glide])
    if text in BRIEF:
        # What is held is the breath after the pop, or the glide.
        return fade(stretch(audio, [(start, end, BRIEF[text], (0.5, 0.85))], quiet), 0.004, 0.25 if text == "w" else 0.07)
    return fade(stretch(audio, [(start, end, 0.9, (0.25, 0.75))], quiet, hiss=text == "z"), 0.03, 0.12)


def breathe(voiced, plain, word, at):
    """Changing the voice weakens what is only breath, which sounds alike from anyone.
    So that part comes from the voice as it was, at the same loudness beside the rest."""
    n = min(len(voiced), len(plain))
    voiced, plain = voiced[:n], plain[:n] * np.sqrt(np.mean(voiced[:n] ** 2) / np.mean(plain[:n] ** 2))
    share = np.zeros(n)
    for i, c in enumerate(word):
        if c in BREATH:
            share[at[i] : at[i + 1] - int(0.005 * RATE)] = 1
    width = int(0.008 * RATE)
    share = np.convolve(share, np.ones(width) / width, "same")
    return voiced * (1 - share) + plain * share


def breaths(word, at):
    return [(at[i], at[i + 1]) for i, c in enumerate(word) if c in BREATH]


def short_is(word, at):
    return [(at[i - 1], at[i + 1]) for i, c in enumerate(word) if c == "ɪ"]


def even(audio, parts):
    """Raises faint sounds, such as "s", to where a phone can play them beside a vowel."""
    loud = [np.sqrt(np.mean(audio[start:end] ** 2)) + 1e-6 for start, end, *_ in parts]
    gain = np.ones(len(audio))
    for (start, end, *_), level in zip(parts, loud, strict=True):
        gain[start:end] = np.clip(0.4 * max(loud) / level, 1, 15)
    width = int(0.016 * RATE)
    return audio * np.convolve(gain, np.ones(width) / width, "same")


def slow(audio, word, at):
    parts = []
    for i, c in enumerate(word):
        if c == "ˈ":
            continue
        vowel = c in VOWELS
        start = at[i - 1] if vowel else at[i]
        parts.append((start, at[i + 1], 0.55 if c in HOLD else 0, (0.15, 0.5) if vowel else (0.25, 0.75)))
    start, end, secs, held = parts[-1]
    parts[-1] = (start, min(len(audio), end + EARLY + int(0.05 * RATE)), secs, held)
    stopped = word[-1] in "bdɡ"
    # Raising a last "g" would raise the end of the vowel before it too, as a blip.
    audio, hums = even(audio, parts[:-1] if stopped else parts), []
    if stopped:
        # A long puff at the end makes "mug" into "muck". What tells them apart is the
        # voice going on while the mouth is closed.
        hum, pop = closing(audio, start, end)
        last = pop + int(0.05 * RATE)
        vowel = np.sqrt(np.mean(audio[parts[-2][0] : parts[-2][1]] ** 2))
        audio = steady(audio, hum, pop, 0.65 * vowel)
        audio[pop - RATE // 200 : last] *= min(1, 0.65 * vowel / np.sqrt(np.mean(audio[pop:last] ** 2)))
        parts[-2] = (parts[-2][0], hum, *parts[-2][2:])
        parts[-1:] = [(hum, pop, 0.14, (0.2, 0.7)), (pop, last, 0, None)]
        hums = [(hum, pop)]
    return fade(stretch(audio, parts, breaths(word, at), hums, short_is(word, at)), 0.008, 0.03)


def cut(places, voiced, out):
    for name, (kind, text, word, starts) in json.loads((places / "places.json").read_text()).items():
        audio, rate = sf.read(voiced / f"{name}.wav")
        assert rate == RATE
        at = [s - EARLY for s in starts[len(LEAD) :]]
        if kind in ("sound", "slow"):
            plain = sf.read(places / f"{name}.wav")[0]
            at = settle(plain, word, at)
            audio = breathe(audio, plain, word, at)
        if kind == "sound":
            clip = sound(audio, text, word, at)
        elif kind == "slow":
            clip = slow(audio, word, at)
        else:
            end = at[len(word)] + EARLY + int(0.08 * RATE)
            clip = fade(audio[at[0] : end], 0.008, 0.04)
        sf.write(out / f"{name}.wav", clip, RATE)


if __name__ == "__main__":
    what, *paths = sys.argv[1:]
    a, b, *c = map(Path, paths)
    if what == "speak":
        speak(json.loads(a.read_text()), b)
    else:
        cut(a, b, *c)
