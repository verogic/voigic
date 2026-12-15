# voigic

Give your videos a consistent, original voice, without cloning anyone.

voigic is a free, open-source desktop app. It designs an original synthetic voice as a blend of the voices that Kokoro v1.0 already has, saves it as a small JSON voice recipe, and narrates scripts with captions. The voice belongs to no real person.

**Status: milestone 0 (workspace).** The repository, the slices and the decisions exist. Nothing speaks yet. See [PROGRESS.md](PROGRESS.md).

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
cargo run -p voigic                  the command line
```

## Decisions

The decisions are in [docs/adr](docs/adr). The installs on first use are in [docs/installing.md](docs/installing.md), and the licences of what voigic uses are in [docs/licences.md](docs/licences.md).

## Licence

MIT (proposed, see ADR 0003). espeak-ng (GPL-3.0) is never linked and never shipped: the user downloads it, and voigic runs it as a separate program.
