# /// script
# requires-python = "==3.11.*"
# dependencies = ["chatterbox-tts", "faster-whisper", "setuptools<80"]
# ///
"""Two jobs for one set of tools:

convert.py voice from to    gives every WAV in `from` Teacher's voice, keeping its timing
convert.py hear folder      writes heard.json: what a listener makes of each WAV there

A single word is hard to make out from nothing. So `word_*.wav` are heard after
`lead.wav`, a separate "Listen carefully", with nothing cut or changed.
"""

import json
import sys
from pathlib import Path

import numpy as np
import soundfile as sf
import torch

torch.set_num_threads(10)
what, folder = sys.argv[1], Path(sys.argv[2])
if what == "voice":
    from chatterbox.vc import ChatterboxVC

    model = ChatterboxVC.from_pretrained("cpu")
    model.set_target_voice(str(Path(__file__).parent / "teacher.flac"))
    for wav in sorted(folder.glob("*.wav")):
        torch.manual_seed(3)
        sf.write(Path(sys.argv[3]) / wav.name, model.generate(str(wav)).squeeze().numpy(), model.sr)
else:
    from faster_whisper import WhisperModel

    model = WhisperModel("small.en", device="cpu", compute_type="int8", cpu_threads=10)

    def listen(audio):
        parts, _ = model.transcribe(audio, beam_size=5, language="en")
        return " ".join(p.text.strip() for p in parts)

    heard = {}
    for wav in sorted(folder.glob("*.wav")):
        if wav.stem.startswith("word_"):
            lead, rate = sf.read(folder / "lead.wav")
            both = np.concatenate([lead, np.zeros(rate // 4), sf.read(wav)[0]])
            sf.write(folder / "both.tmp", both, rate, format="WAV")
            heard[wav.stem] = listen(str(folder / "both.tmp"))
        else:
            heard[wav.stem] = listen(str(wav))
    (folder / "heard.json").write_text(json.dumps(heard))
