# Progress

Last update: 2026-12-15 (milestone 1). The plan is the founder's `apps/voigic/development-plan.md` (verogic project folder). This file is the short map between sessions.

## Milestones

| # | Milestone | Status | Done when |
|---|---|---|---|
| 0 | Workspace | **done** (2026-12-15) | The repository exists with smith, CI, the slices empty, the ADRs, PROGRESS.md and licences.md |
| 1 | Speak from the command line | **built, one check open** | `voigic speak --recipe r.json "text"` writes a WAV that matches kokoro-onnx for the same blend |
| 2 | Installs | to do | `voigic doctor` and `voigic install` fetch the model, the voices and espeak-ng with pinned hashes and consent, on Windows |
| 3 | Voice designer | to do | The desktop app blends voices, plays the test sentence, compares A/B and saves recipes. The device check catches silent output |
| 4 | Narration | to do | Script to blocks, pauses, the pronunciation list, export of WAV, WebVTT, SRT, transcript and timing JSON |
| 5 | Bridge | to do | `website/videos` narrates with a voigic recipe. Both pargic videos render with the new voice |
| 6 | Release | to do | Signed Windows installer, GitHub release, product page on verogic.com, entry in the claims register |
| 7 | macOS and Linux | to do | The same installs and device check on both, with their own pinned downloads |

## Done

- Milestone 0 (2026-12-15): smith workspace made with `smith new` and `smith add` (smith 3.20.2). Projects `apps/desktop` (React, Tauri, Jest, ESLint, `@verogic/react` 0.21, Tailwind 4), `apps/cli` (crate `voigic`), `libs/core` (crate `voigic-core`) and `libs/recipe-format` (`@voigic/recipe-format`). The ten core slices exist as empty modules. ADRs 0001 to 0007, `docs/installing.md`, `docs/licences.md`, MIT `LICENSE`. `smith verify`, `cargo check`, `cargo clippy -D warnings` and `cargo fmt --check` pass, and so does `cargo check` of `apps/desktop/src-tauri`.

- Milestone 1 (2026-12-15), built: `voigic speak --recipe r.json "text"` writes a 16-bit PCM WAV. Slices in `libs/core`: `voice_recipe` (read, validate, normalise), `voice_blend` (`.npz` voice file, weighted sum in `f32`), `speak` (phonemizer 3.6 punctuation rules, Kokoro vocabulary, style row, librosa trim), `export` (WAV as libsndfile 1.2 writes it), `integrations/espeak_ng` (the program, one call for each chunk), `integrations/onnx_runtime` (`ort` with `load-dynamic`, ADR 0008). `libs/recipe-format` has the TypeScript types and the JSON schema of the recipe. ADRs 0008 and 0009.
- Measured: for the same phonemes, the samples equal kokoro-onnx 0.6.1 exactly (difference 0) in the three golden cases (`libs/core/tests/golden`, en-gb, en-us, pt-br, 1 to 3 voices, speeds 0.9 to 1.2). A whole `voigic speak` WAV was byte-identical to kokoro-onnx plus `soundfile.write(..., "PCM_16")`. The phonemes equal phonemizer for 18 test sentences out of 18, with espeak-ng's library behind a stand-in program.

## Remaining

- Milestone 1, open check: run with the real espeak-ng program (`cargo test -p voigic-core --test golden_speech_test -- --ignored phonemes`). espeak-ng is not on this computer yet. If its phonemes differ from the library's, record the differences and decide.
- Milestone 2 is next after that.
- The repository is local only. No GitHub repository and no push yet: the founder decides.
- Logo (2026-12-15): `assets/brand` holds the symbol and the wordmark; the app icons and the favicon come from the symbol. The colour is `#dd3c92`, the family hue `pink`. Follow-up for the user: voigic in the design system (`@verogic/react` product and `ProductLogo`, the talogic repository). Until an npm release knows voigic, the window uses `data-hue="pink"`.
- The Jest projects run with `--passWithNoTests`: `libs/recipe-format` holds types and a schema only, and the desktop app has no screen yet.
- The window was built but not opened (`npm run tauri dev`).

## Decisions

- Rust slice folders are snake_case (`features/voice_recipe`), as a Rust module name cannot hold `-`.
- `libs/core` uses the `features` and `integrations` zones of the plan, not slices directly under `src/`.
- MIT is proposed, not final (ADR 0003). A lawyer checks the espeak-ng reading before milestone 6 (ADR 0007).
- A block longer than 510 phonemes is refused, not split. Narration (milestone 4) splits scripts into sentences.
- `voigic speak` writes 16-bit PCM like the website's `speak-kokoro.py` (`floor(x * 32768)`, as libsndfile 1.2), so its files can replace the old ones.
- The golden tests are `#[ignore]` (they need the 325 MB model); CI runs the unit tests only.
