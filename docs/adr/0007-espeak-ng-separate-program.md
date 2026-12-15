# ADR 0007: espeak-ng is a separate program, never linked and never shipped

- Status: accepted (a legal check stays open)
- Date: 2026-12-15

## Context

Kokoro needs IPA phonemes. kokoro-onnx gets them from espeak-ng, which is GPL-3.0. Linking it into voigic, or shipping it in the installer, would bring the GPL to voigic, which is MIT (ADR 0003).

## Decision

voigic runs espeak-ng as a separate program: text in, IPA out. Only the slice `libs/core/src/integrations/espeak_ng` starts it. voigic never links espeak-ng and never puts it in the installer. On first start the user downloads it from the official GitHub release, with consent, pinned by sha256 (ADR 0005).

## Consequences

- The voigic code stays MIT.
- One process start for each batch of sentences. For narration that takes seconds, this cost is small.
- A lawyer must confirm the separate-program reading of the GPL before a wide release (milestone 6).
