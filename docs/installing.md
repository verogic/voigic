# Installing what voigic needs

**Status: works on Windows from the command line (milestone 2).** The window's first-start wizard comes in milestone 3 and uses the same core. The design copies loomgic's `docs/installing.md` and its `runtime_install` slice (ADR 0005).

**The rule.** The voigic installer holds only voigic. voigic downloads other people's files from their official source onto the user's own computer, and never ships them. The user always has four choices: install it for me, show me the command and I run it, I have it already (point to it), not now. Nothing downloads without an explicit agreement (`--yes`, or "y" at the prompt). A licence that the user must accept needs its id too. No file today needs that.

**What voigic needs.**

| Runtime | What | Version | Licence | Source | Size |
|---|---|---|---|---|---|
| `kokoro` | Kokoro model and voices (`kokoro-v1.0.onnx`, `voices-v1.0.bin`) | 1.0 | Apache-2.0 | the kokoro-onnx GitHub release `model-files-v1.0` | 325.5 MB + 28.2 MB |
| `onnxruntime` | ONNX Runtime library (`onnxruntime.dll`) | 1.32.0 | MIT | the official Microsoft GitHub release | 96.9 MB zip (x64), 97.5 MB (arm64) |
| `espeak-ng` | espeak-ng program and data | 1.52.0 | GPL-3.0-or-later | the official espeak-ng GitHub release (MSI) | 12.8 MB |
| — | FFmpeg (only for MP3) | — | LGPL or GPL, by build | not installed by voigic | — |

voigic runs espeak-ng and FFmpeg as separate programs and never links them (ADR 0007). It loads ONNX Runtime at run time (ADR 0008). FFmpeg has several good sources and two licence flavours, so voigic finds it or shows the install command (`winget install Gyan.FFmpeg`), as loomgic does.

**Where it goes.** `~/.voigic/runtimes/<runtime>/<version>/`, with an `install.json` that records the version, the main file, the licence and the pinned files. No administrator rights and nothing outside that folder. The espeak-ng MSI is extracted with `msiexec /a` (an administrative install): this writes no registry entry and adds nothing to "Installed apps". A program that the user installed is never touched.

**What is checked.** `libs/core/src/features/runtime_install/runtime_downloads.json` pins, for each file and platform, the version, the official address, the size and the sha256. A file that is not that file is thrown away and nothing is installed. The work happens in a folder beside the target and moves in at the end, so a failure or a stop leaves nothing half-installed. A voice recipe names the sha256 of its model, so a changed model is refused there too.

**The commands.**

```
voigic doctor [--json]                       what voigic found, where, and what is missing
voigic doctor --speak                        the same, then the device check
voigic install kokoro --plan                 what it would do (addresses, sizes, sha256, licence, folder)
voigic install kokoro                        shows the plan and asks "y/N" (refuses without a terminal)
voigic install all --yes                     installs every runtime
voigic install kokoro --yes --from <folder>  "I have it already": copies the files from a folder
                                             and checks their sha256 like a download
voigic install espeak-ng --yes --json        one JSON object a line: plan, progress
                                             (downloading, copying, verifying, extracting),
                                             installed, or failed { message }
```

Exit codes of `install`: 0 installed, 1 failed, 2 wrong arguments, 3 the user did not agree. `doctor` gives 0 when everything is there (and the check passed), else 1.

**Where voigic looks, in order.** `speak`, `doctor` and the window use the same order.

| Runtime | Order |
|---|---|
| `kokoro` (a folder with both files) | `--model <folder>`, then `VOIGIC_MODEL_DIR`, then `~/.voigic/runtimes/kokoro/<newest>` |
| `onnxruntime` | `--onnxruntime <file>`, then `ORT_DYLIB_PATH`, then `~/.voigic/runtimes/onnxruntime/<newest>`, then the folder of the voigic program |
| `espeak-ng` | `--espeak-ng <program>`, then `VOIGIC_ESPEAK_NG`, then `~/.voigic/runtimes/espeak-ng/<newest>`, then the PATH, then `C:\Program Files\eSpeak NG` |

When the espeak-ng program's folder holds `espeak-ng-data`, voigic passes it with `--path`. An extracted espeak-ng needs it, or it stops with an access violation.

**The device check.** `voigic doctor --speak` speaks "voigic is ready." with `bf_emma` and confirms that the audio is not silent (peak at least 0.001, every sample a number). Silent output fails the check, with a message that says what to try. This is the failure that Kokoro Web hid. On the development laptop the debug build gave 1.37 s of audio, peak 0.72, in 7.6 s including the model load (a measurement, not a claim).

**Verified.** On Windows 11 x64: all three runtimes installed from their official addresses (kokoro also from a local folder), `doctor --speak` passed, and the golden tests gave bit-identical samples with the downloaded ONNX Runtime 1.32.0 and espeak-ng 1.52.0.

**Parler-TTS (experimental).** `voigic install parler-tts` (or the card in the voice designer) downloads the official `model.safetensors` (3.5 GB) and `tokenizer.json` of parler-tts/parler-tts-mini-v1 from Hugging Face, at revision `0392b9451a601e528fd863bbb0598431fee810d9`, with pinned sha256 values. voigic then builds the model in `~/.voigic/runtimes/parler-tts/mini-1`: it writes the graphs that ship with voigic (`libs/core/assets/parler-mini-1`), converts each weight to float16 as `weights-map.json` says (a copy, a transposed copy or a DAC weight-norm pair), checks each weight file against the sha256 in the map, and deletes `model.safetensors`. The model takes about 1.7 GB; the install needs 5.2 GB free while it runs. On the development PC the build took 11 s. `voigic install onnxruntime-directml` (Windows x64) installs ONNX Runtime 1.24.4 with DirectML 1.15.4 from NuGet, so that the graphics card runs Parler-TTS; without it Parler-TTS runs on the processor (on the development PC: 11.6 s of speech in 24.3 s, model load included, about half real-time speed). macOS and Linux use the processor build of ONNX Runtime; Parler-TTS is not yet tested there. On a Mac, `VOIGIC_PARLER_DEVICE=coreml` runs the decoder and the audio decoder through CoreML on the graphics chip, with 32-bit arithmetic. This is experimental and untested: it stays off by default until a measurement on a Mac shows that it is faster and sounds the same. To measure, speak the same jobs file twice and compare the times and the audio: `time voigic speak --recipe <voice> --jobs <jobs.json>`, then the same command with `VOIGIC_PARLER_DEVICE=coreml` in front. The first line of output names the device. `all` installs neither: name them.

**Not done.** The window's wizard (milestone 3). macOS and Linux pins (milestone 7).
