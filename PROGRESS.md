# Progress

Last update: 2026-12-15. The plan is the founder's `apps/voigic/development-plan.md` (verogic project folder). This file is the short map between sessions.

## Milestones

| # | Milestone | Status | Done when |
|---|---|---|---|
| 0 | Workspace | **done** (2026-12-15) | The repository exists with smith, CI, the slices empty, the ADRs, PROGRESS.md and licences.md |
| 1 | Speak from the command line | to do | `voigic speak --recipe r.json "text"` writes a WAV that matches kokoro-onnx for the same blend |
| 2 | Installs | to do | `voigic doctor` and `voigic install` fetch the model, the voices and espeak-ng with pinned hashes and consent, on Windows |
| 3 | Voice designer | to do | The desktop app blends voices, plays the test sentence, compares A/B and saves recipes. The device check catches silent output |
| 4 | Narration | to do | Script to blocks, pauses, the pronunciation list, export of WAV, WebVTT, SRT, transcript and timing JSON |
| 5 | Bridge | to do | `website/videos` narrates with a voigic recipe. Both pargic videos render with the new voice |
| 6 | Release | to do | Signed Windows installer, GitHub release, product page on verogic.com, entry in the claims register |
| 7 | macOS and Linux | to do | The same installs and device check on both, with their own pinned downloads |

## Done

- Milestone 0 (2026-12-15): smith workspace made with `smith new` and `smith add` (smith 3.20.2). Projects `apps/desktop` (React, Tauri, Jest, ESLint, `@verogic/react` 0.21, Tailwind 4), `apps/cli` (crate `voigic`), `libs/core` (crate `voigic-core`) and `libs/recipe-format` (`@voigic/recipe-format`). The ten core slices exist as empty modules. ADRs 0001 to 0007, `docs/installing.md`, `docs/licences.md`, MIT `LICENSE`. `smith verify`, `cargo check`, `cargo clippy -D warnings` and `cargo fmt --check` pass, and so does `cargo check` of `apps/desktop/src-tauri`.

## Remaining

- Milestone 1 is next. Not started.
- The repository is local only. No GitHub repository and no push yet: the founder decides.
- `@verogic/react` has no voigic product. The window uses the verogic accent (`theme.config.ts`) until voigic gets a hue, a logo and a wordmark in the design system.
- The Jest projects run with `--passWithNoTests` until milestone 1 adds the first tests.
- The window was built but not opened (`npm run tauri dev`).

## Decisions

- Rust slice folders are snake_case (`features/voice_recipe`), as a Rust module name cannot hold `-`.
- `libs/core` uses the `features` and `integrations` zones of the plan, not slices directly under `src/`.
- MIT is proposed, not final (ADR 0003). A lawyer checks the espeak-ng reading before milestone 6 (ADR 0007).
