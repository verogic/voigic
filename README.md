<p align="center">
  <img src="assets/brand/voigic-symbol.svg" alt="voigic" width="128">
</p>

# voigic

Give your videos a consistent, original voice, without cloning anyone.

voigic is a free, open-source desktop app. It designs an original synthetic voice as a blend of the voices that Kokoro v1.0 already has, saves it as a small JSON voice recipe, and narrates scripts with captions. The voice belongs to no real person.

**Status: milestone 4 (narration).** The desktop app has a first-start wizard, the voice designer and the narration view. `voigic speak` and `voigic narrate` do the same from the command line, with the same samples as kokoro-onnx for the same blend. The app is not released yet. See [PROGRESS.md](PROGRESS.md).

## Layout

A smith monorepo with vertical feature slices.

```
apps/desktop/        Tauri 2 app: React front end with @verogic/react, Rust back end
apps/cli/            the voigic command line (speak, doctor, install)
libs/core/           Rust: engines, recipes, narration, installs; used by both apps
libs/recipe-format/  TypeScript types and a JSON schema for voice recipes and projects
docs/                ADRs, installing.md, licences.md
```

The slices of `libs/core`:

| Slice | Outcome |
|---|---|
| `features/voice_recipe` | Read, validate, save and normalise a voice recipe |
| `features/voice_blend` | Turn a recipe into one style vector |
| `features/speak` | Text to audio for one block |
| `features/narration` | Script to blocks, pauses, the pronunciation list, the timing |
| `features/export` | WAV, MP3, WebVTT, SRT, transcript and timing JSON |
| `features/doctor` | What is missing, and the device check |
| `features/runtime_install` | Pinned downloads with consent |
| `integrations/onnx_runtime` | Load the model and run it |
| `integrations/espeak_ng` | Run espeak-ng as a separate program, text in, IPA out |
| `integrations/ffmpeg` | Run FFmpeg as a separate program, for MP3 |

## Work on it

You need Node 24, Rust 1.99.1 (`rust-toolchain.toml`) and [smith](https://github.com/monosmith-app/monosmith).

```
npm install
smith verify                         lint, typecheck, tests and build of every project
cd apps/desktop && npm run tauri dev the window
cargo run -p voigic -- speak ...     the command line
cargo test -p voigic-core --test golden_speech_test -- --ignored   the comparison with kokoro-onnx (needs the model)
```

## Speak

You need the Kokoro v1.0 files, an ONNX Runtime library and espeak-ng. voigic fetches the pinned files from their official sources, after you agree, into `~/.voigic/runtimes`. [docs/installing.md](docs/installing.md) has the details.

```
voigic install all              shows each download (address, size, sha256, licence) and asks
voigic doctor --speak           what voigic found, then a test sentence that must not be silent
voigic speak --recipe docs/examples/verogic-narrator.json "Give your videos a consistent, original voice."
voigic speak --recipe r.json --out intro.wav --json "Text"    one JSON object: ok, file, seconds, sampleRate, samples, phonemes
echo Text | voigic speak --recipe r.json -                       the text from standard input
voigic speak --recipe r.json --jobs jobs.json                    a batch of { text, file, speed }, one model load (docs/bridge.md)
```

## Narrate

```
voigic narrate --recipe docs/examples/verogic-narrator.json --script docs/examples/intro.md --pronunciations docs/examples/pronunciations.json
```

This writes `intro.wav`, `intro.vtt`, `intro.srt`, `intro.txt` and `intro.timing.json` beside the script, and `intro.mp3` with `--mp3` when FFmpeg is present. [docs/narration.md](docs/narration.md) has the script rules, the pronunciation list and the file formats.

The output of `speak` is a mono 16-bit PCM WAV file at 24 kHz. One block is at most 510 phonemes, about 3 or 4 sentences. voigic speaks British and American English, Brazilian Portuguese, Spanish, French, Italian, Hindi, Mandarin Chinese and Japanese (`language`: `en-gb`, `en-us`, `pt-br`, `es`, `fr-fr`, `it`, `hi`, `zh`, `ja`), each with Kokoro's voices for it. Japanese needs a dictionary that is not in the installer (UniDic, 46 MB to download): install it with `voigic install japanese-dictionary`, or with the button that the voice designer shows when you pick Japanese; a blend may also mix in voices of other accents. A recipe is a small JSON file (`voigic.voice/1`); `libs/recipe-format` has its TypeScript types and JSON schema. A recipe with voice transformers is `voigic.voice/2`: an optional `transformers` object with `pitchSemitones` (-12 to 12, formants kept), `formantSemitones` (-6 to 6, pitch kept), `equaliserDb` (five gains from -12 to 12 dB at 120 Hz, 500 Hz, 1.5 kHz, 4 kHz and 9 kHz), `attack` and `sustain` (-100 to 100, a transient shaper) `compression` (0 to 100) and `melody`. A melody makes the pitch follow random notes (`"source": "notes"` with a `seed`, a `scale`, a `rangeSemitones` and `notesPerSecond`) or the rise and fall of another Kokoro voice that speaks the same text (`"source": "voice"` with a `voice` and a `depth` from 0 to 300 %; 0 % makes the voice flat), with an `amount` and a `glideMs`. The notes are relative to the voice's own middle pitch. voigic applies them in that order after the speech, and keeps the length. A recipe with no transformers stays version 1, so older voigic versions still read it; they refuse version 2, so they never speak a transformed voice with the wrong sound. The Describe tab of the voice designer asks a model in Ollama on this computer (127.0.0.1:11434 only; nothing leaves the computer) to change the speed and the transformers from words such as "warmer and a bit slower" or "a small cartoon mouse". The new settings apply at once, with a list of what changed, to keep or undo. Ollama is optional: without it, the tab says how to install it. The window saves recipes as `.voigic` files, and the installers make a double-click on one open it in voigic (in the open window when voigic runs already). The window and the CLI also open recipes saved as `.json`.

## Desktop app

```
npm install
npm run tauri dev -w apps/desktop      the window, with reload and devtools
npx tauri build                        (in apps/desktop) the release program and the NSIS installer
```

The installer is `dist/cargo/release/bundle/nsis/voigic_<version>_x64-setup.exe`. It installs for the current user, with no administrator rights. ADR 0010 lists how the window stays a desktop app (no browser keys, no browser context menu, no navigation, a strict CSP). In a plain browser, `npm start -w apps/desktop` shows the screens with a stand-in core that plays a tone.

smith releases the app from the conventional commits on `main`: CI builds installers for Windows x64, macOS (Apple silicon and Intel) and Linux x64 and publishes them, with checksums, as a GitHub Release (`voigic-<version>-<platform>.<ext>`). The installers are not signed yet. On macOS and Linux the first-start wizard downloads ONNX Runtime from its official release (1.23.2 on Intel Macs, the last built for them) and installs espeak-ng with the package manager: Homebrew on macOS, and apt-get, dnf, pacman or zypper on Linux, which asks for the administrator password.

## Decisions

The decisions are in [docs/adr](docs/adr). The installs on first use are in [docs/installing.md](docs/installing.md), and the licences of what voigic uses are in [docs/licences.md](docs/licences.md).

## Licence

MIT (proposed, see ADR 0003). espeak-ng (GPL-3.0) is never linked and never shipped: the user downloads it, and voigic runs it as a separate program.
