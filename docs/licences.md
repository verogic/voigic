# Licences of what voigic is built with

Written 2026-12-15. This page records **what voigic uses and under which licences, as the packages say about themselves**. It is an inventory and a policy, not a legal opinion. The questions that need one are at the end and stay open.

## What is bundled and what is not

| What | How voigic uses it | Licence situation |
|---|---|---|
| voigic code | shipped | MIT (`LICENSE`, ADR 0003, proposed) |
| Tauri 2 and its crates | linked into the desktop app | permissive (MIT OR Apache-2.0); list them when the first release is built |
| ONNX Runtime (through the `ort` crate) | shipped inside the app, from milestone 1 | MIT |
| Kokoro v1.0 model and voices | **not packaged**: downloaded on first use from the official release, pinned by sha256, with consent | Apache-2.0 |
| **espeak-ng** | **not packaged and never linked**: downloaded by the user with consent from the official GitHub release, and run as a separate program (ADR 0007) | GPL-3.0; nothing of it is linked or shipped, so its licence does not reach voigic |
| **FFmpeg** | **not installed by voigic**: the app finds it or shows the install command, and runs it as a separate program for MP3 | LGPL or GPL, by build; the user's build decides |

## The crates and packages

Milestone 0 has no dependencies in `libs/core` and `apps/cli`. The desktop app has Tauri, React and `@verogic/react` (MIT). When milestone 1 adds the first crates, copy loomgic's `tools/list_licences.py` and put its tables here.

## Models

The licence of the code does not change the licence of a model. A model with a non-commercial licence (for example F5-TTS or XTTS) binds the people who use its weights, whatever the licence of the app. verogic's own product videos are commercial use, so verogic may not use those engines for them.

voigic may still offer such an engine later, if each download shows its licence and the user accepts it (`--accept <licence>`), as loomgic requires. Choose the engines for verogic's own videos from permissive weights only.

## Policy for adding a dependency

A new dependency must be, by what its package says: MIT, Apache-2.0, BSD, ISC, Zlib, Unlicense, CC0 or Unicode, alone or in an `OR` that includes one of them. Before it goes in, look at what it adds, including what it brings along.

A different licence needs a written decision first (an issue or a line on this page):

- **GPL, AGPL, SSPL, a custom licence, or no licence**: not accepted into the core, the command line or the desktop app. A GPL program may only be a separate program that the user downloads, as espeak-ng is.
- **LGPL** (also as a dynamic library): a decision about how it is linked and how a user can replace it.
- **MPL-2.0**: acceptable as an unmodified dependency; record it here so the notice and the source of those files can go with the program.
- A model or data file: read its own licence where it comes from, and write it in `docs/installing.md`.

## Still open

These need a person with the right to decide:

1. A lawyer must confirm the separate-program reading of the GPL for espeak-ng before a wide release (milestone 6).
2. Whether a shipped binary needs a third-party notices file, and its content.
3. The final choice of MIT for the voigic code (ADR 0003 is proposed).
