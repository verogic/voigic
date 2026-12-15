# ADR 0006: Kokoro v1.0 is the first engine

- Status: accepted
- Date: 2026-12-15

## Context

voigic blends the voices that a text-to-speech model already has, so the result belongs to no real person. Kokoro v1.0 has 82 million parameters, 54 voices and an Apache 2.0 licence for the model and the voices. It runs on a laptop CPU through ONNX Runtime. The founder's blend `bf_emma*0.8 + af_heart*0.2` worked with kokoro-onnx.

## Decision

Kokoro v1.0 is the only engine of version 1. The core defines one engine contract: list voices, blend, speak, licence and requirements. Kokoro implements it. A voice recipe names the engine, its version and the sha256 of the model.

## Consequences

- verogic may use the result in its own commercial videos, because the weights are permissive.
- Version 1 has no cloning and no voice design from a text description.
- Later engines (Maya1, Ming-3.0-tts, a cloning engine) implement the same contract, so the designer and narration do not change.
- Milestone 1 compares voigic's samples with kokoro-onnx for the same recipe.
