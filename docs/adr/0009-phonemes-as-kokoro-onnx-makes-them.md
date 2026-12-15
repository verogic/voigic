# ADR 0009: voigic makes phonemes as kokoro-onnx does, around the espeak-ng program

- Status: accepted (the check against the espeak-ng program stays open)
- Date: 2026-12-15

## Context

kokoro-onnx 0.6.1 gets phonemes from phonemizer 3.6, which calls the espeak-ng library and adds its own rules: it cuts the text at punctuation, phonemizes each chunk alone, puts the marks back, keeps the stress marks, and phonemizes chunks that only quotes or brackets separate together. voigic must not link espeak-ng (ADR 0007), so it runs the espeak-ng program.

## Decision

voigic ports phonemizer's rules to Rust (`libs/core/src/features/speak`) and calls `espeak-ng -q -b 1 --ipa -v <language>` once for each chunk, the text on standard input. It keeps only the characters of the Kokoro vocabulary and makes the spaces single, as kokoro-onnx does. A block is at most 510 phonemes; voigic refuses a longer block and does not split it (narration splits the script into sentences in milestone 4).

## Consequences

- With the espeak-ng library of kokoro-onnx behind the same interface, voigic gave the same phonemes as phonemizer for 18 test sentences out of 18 (punctuation, quotes, brackets, numbers, decimals, en-gb, en-us, pt-br).
- One process starts for each chunk, about 20 ms each. For a block of a few sentences, the model run is much longer.
- The espeak-ng program and the espeak-ng library of kokoro-onnx (`espeakng_loader` 0.2.4) can differ in version and data. Run `cargo test -p voigic-core --test golden_speech_test -- --ignored phonemes` with the real program to see it.
