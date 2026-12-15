# ADR 0008: ONNX Runtime is a library file that voigic loads at run time

- Status: accepted
- Date: 2026-12-15

## Context

voigic runs Kokoro through the `ort` crate. By default `ort` downloads a prebuilt ONNX Runtime from its own server while the program builds, and links it. A recipe must give the same samples as kokoro-onnx, and kokoro-onnx uses the `onnxruntime.dll` of the Python package.

## Decision

voigic uses `ort` with `load-dynamic` and without `download-binaries`. ONNX Runtime (MIT) is a library file that voigic loads when it starts to speak. `voigic speak` finds it with `--onnxruntime`, then `ORT_DYLIB_PATH`, then beside the voigic program. The `ort` version is pinned (`=2.0.0-rc.15`).

## Consequences

- Nothing downloads while voigic builds, so CI needs no ONNX Runtime to check and test.
- With the same ONNX Runtime as kokoro-onnx (1.32), the samples are bit-identical (milestone 1, `libs/core/tests/golden_speech_test.rs`).
- The release must ship the ONNX Runtime library beside the program (milestone 6), or install it on first use with the pinned downloads (milestone 2). This choice is open.
- A different ONNX Runtime version can change the last bits of the samples. The golden test shows it.
