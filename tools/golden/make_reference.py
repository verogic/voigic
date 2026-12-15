"""Writes the golden samples that voigic must match: kokoro-onnx with the same blend.

Usage: python tools/golden/make_reference.py <model folder> <output folder>

The model folder holds kokoro-v1.0.onnx and voices-v1.0.bin. For each case below the script
writes <case>.json (the recipe, the text, the phonemes from phonemizer and the versions) and
<case>.f32 (the samples of Kokoro.create, little-endian float32). Run it with kokoro-onnx 0.6.1.
"""

import importlib.metadata
import json
import sys
from pathlib import Path

import numpy as np
from kokoro_onnx import Kokoro

MODEL_SHA256 = "7d5df8ecf7d4b1878015a32686053fd0eebe2bc377234608764cc0ef3636a6c5"

CASES = {
    "founder-blend-en-gb": {
        "blend": [("bf_emma", 0.8), ("af_heart", 0.2)],
        "language": "en-gb",
        "speed": 1.0,
        "text": "Give your videos a consistent, original voice, without cloning anyone.",
    },
    "three-voices-en-us": {
        "blend": [("am_michael", 3.0), ("bm_george", 2.0), ("af_bella", 1.0)],
        "language": "en-us",
        "speed": 1.2,
        "text": 'He said "yes" twice: at 3.5 seconds, then (quietly) again!',
    },
    "one-voice-pt-br": {
        "blend": [("pf_dora", 1.0)],
        "language": "pt-br",
        "speed": 0.9,
        "text": "Olá! Este é o voigic, uma voz original.",
    },
}


def blend(kokoro: Kokoro, parts: list[tuple[str, float]]) -> np.ndarray:
    """Weighted sum of the voice tables, with the weights normalised to a sum of 1."""
    total = sum(weight for _, weight in parts)
    style = None
    for voice, weight in parts:
        term = kokoro.get_voice_style(voice) * (weight / total)
        style = term if style is None else style + term
    return style


def main() -> None:
    """Writes every case into the output folder."""
    if len(sys.argv) != 3:
        raise SystemExit("Usage: make_reference.py <model folder> <output folder>")
    folder, out = Path(sys.argv[1]), Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    kokoro = Kokoro(str(folder / "kokoro-v1.0.onnx"), str(folder / "voices-v1.0.bin"))
    versions = {
        name: importlib.metadata.version(name)
        for name in ("kokoro-onnx", "phonemizer", "onnxruntime", "espeakng-loader", "numpy")
    }
    for name, case in CASES.items():
        phonemes = kokoro.tokenizer.phonemize(case["text"], case["language"])
        phonemes = " ".join(phonemes.split())
        samples, rate = kokoro.create(
            case["text"], voice=blend(kokoro, case["blend"]), speed=case["speed"], lang=case["language"]
        )
        assert rate == 24000
        recipe = {
            "format": "voigic.voice/1",
            "name": name,
            "engine": {"id": "kokoro", "version": "1.0", "modelSha256": MODEL_SHA256},
            "blend": [{"voice": voice, "weight": weight} for voice, weight in case["blend"]],
            "language": case["language"],
            "speed": case["speed"],
            "pitchSemitones": 0,
        }
        record = {"recipe": recipe, "text": case["text"], "phonemes": phonemes, "samples": len(samples), "versions": versions}
        (out / f"{name}.json").write_text(json.dumps(record, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        np.asarray(samples, dtype="<f4").tofile(out / f"{name}.f32")
        print(f"{name}: {len(samples)} samples, {phonemes}")


if __name__ == "__main__":
    main()
