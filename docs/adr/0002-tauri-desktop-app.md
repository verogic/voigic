# ADR 0002: voigic is a free desktop app on Tauri 2

- Status: accepted
- Date: 2026-12-15

## Context

On 14 December 2026 the founder tested Kokoro Web, a browser tool for the same model. It reported success but gave 0 seconds of audio, on WebGPU and on CPU. The same voice blend worked at the first attempt with kokoro-onnx on the same computer. The browser was the part that failed.

daygic and loomgic already have a Tauri 2 setup: a React front end with `@verogic/react`, a Rust back end, the tray, signing and release.

## Decision

voigic is a desktop app on Tauri 2, set up as daygic's `apps/desktop`. The model runs in Rust through ONNX Runtime, not in the web view. A command line (`apps/cli`) uses the same core (`libs/core`), so scripts and CI can narrate without the window.

## Consequences

- No browser in the speech chain, so the failure of Kokoro Web cannot occur in the same way.
- The app can read and write files, run espeak-ng as a separate program and keep a model on the disk.
- Each platform needs its own build and its own pinned downloads. Windows comes first (milestone 6), macOS and Linux after (milestone 7).
