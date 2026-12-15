# ADR 0003: The voigic code is open source under MIT

- Status: proposed
- Date: 2026-12-15

## Context

voigic earns no money (ADR 0004). Its value to verogic is trust: people can read what it does. The parts it uses have permissive licences (ONNX Runtime MIT, Kokoro Apache 2.0), except espeak-ng (GPL-3.0), which stays a separate program (ADR 0007).

## Decision

The voigic code is open source under the MIT licence. `LICENSE` holds the MIT text. The founder proposed MIT on 15 December 2026. Confirm it before the first public release, and change `LICENSE` and this ADR if the choice changes.

## Consequences

- Anyone may use, change and ship the code, also in commercial work.
- The licence of the code does not change the licence of a model. A model with a non-commercial licence binds the people who use its weights, whatever the licence of the app. See `docs/licences.md`.
- A new dependency must follow the policy in `docs/licences.md`, so that the MIT reading stays true.
