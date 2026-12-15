# ADR 0005: The installer holds only voigic; models and tools download on first use, with consent

- Status: accepted
- Date: 2026-12-15

## Context

The Kokoro model and voices are about 330 MB. espeak-ng is GPL-3.0 (ADR 0007). loomgic already downloads runtimes from the official source, pinned by version, address, size and sha256, and only after the user agrees (`libs/core/src/runtime_install` in loomgic).

## Decision

The voigic installer holds only voigic. On first start, a wizard lists what is missing (the model, the voices, espeak-ng) with the address, size, licence and folder of each. The user chooses "install for me", "show me the command", "I have it already" or "not now". voigic copies loomgic's `runtime_install` slice into `libs/core/src/features/runtime_install`. A shared crate comes when a third app needs it.

## Consequences

- A small installer, and no redistribution of other people's files.
- Nothing downloads without an explicit yes (`--yes` on the command line). A download whose sha256 does not match is refused, and a failure leaves nothing half-installed.
- The app needs a network once, or a local file that the user points to.
- Details: `docs/installing.md`.
