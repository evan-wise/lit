# /// script
# requires-python = "==3.12.*"
# dependencies = ["qwen-tts", "torch", "torchaudio", "soundfile"]
# [[tool.uv.index]]
# url = "https://download.pytorch.org/whl/cpu"
# name = "torch"
# explicit = true
# [tool.uv.sources]
# torch = { index = "torch" }
# torchaudio = { index = "torch" }
# ///
"""Says things in Teacher's voice, with Qwen3-TTS: say.py jobs.json folder [seed]

`teacher.flac` is that voice. Qwen made it from a description, so it is nobody's, and
every clip copies it, so that they all sound like the same person.
"""

import json
import sys
from pathlib import Path

import soundfile as sf
import torch
from qwen_tts import Qwen3TTSModel

HERE = Path(__file__).parent
SAID = (
    "Hello! I'm Wiz. Let's read together! The cat sat on the big red mat. "
    "Then a dog ran in! Can you find the picture of the sun?"
)

jobs = list(json.loads(Path(sys.argv[1]).read_text()).items())
out, seed = Path(sys.argv[2]), int(sys.argv[3]) if len(sys.argv) > 3 else 1
torch.set_num_threads(10)
model = Qwen3TTSModel.from_pretrained(
    "Qwen/Qwen3-TTS-12Hz-1.7B-Base", device_map="cpu", dtype=torch.float32
)
voice = model.create_voice_clone_prompt(ref_audio=str(HERE / "teacher.flac"), ref_text=SAID)
# Those of a length together, as each batch takes as long as its longest.
jobs.sort(key=lambda job: len(job[1]))
for i in range(0, len(jobs), 6):
    batch = jobs[i : i + 6]
    torch.manual_seed(seed * 1000 + i)
    audio, rate = model.generate_voice_clone(
        text=[text for _, text in batch],
        language=["English"] * len(batch),
        voice_clone_prompt=voice * len(batch),
    )
    for (name, _), a in zip(batch, audio, strict=True):
        sf.write(out / f"{name}.wav", a, rate)
    print(f"said {i + len(batch)} of {len(jobs)}", flush=True)
