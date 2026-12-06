# 0010. Bounded determinism for the combat tier

- **Status:** Accepted
- **Date:** 2026-12-05
- **Supersedes:** the determinism caveat in ADR 0003 (the fixed-timestep decision stands)
- **Superseded by:** none

## Context

ADR 0003 established fixed-tick, deterministic-friendly simulation. ADR 0009 makes rollback the default for the combat tier, which requires peers to produce identical results from identical inputs and seed. The genre also demands thousands of sprites and tens of thousands of particles, which must not pay determinism costs.

Applying determinism to the entire world is neither necessary nor affordable. The decision is therefore a boundary, not a global policy.

## Decision

- Determinism is bounded to the **combat tier**: players, hitboxes, projectiles, timers, ability state, and seeded RNG must be reproducible from inputs plus seed.
- The **cosmetic tier** (particles, decorative sprites, visual effects) is relaxed, simulated locally, and never part of rollback or synchronization.
- Combat-tier simulation must not read wall-clock time, OS state, or unordered iteration order.
- Deterministic math posture for M3:
  - A `SimScalar` alias isolates the numeric type used by combat-tier gameplay.
  - No fast-math; avoid fused-multiply-add contraction differences; do not use `libm` transcendentals. Use engine-owned deterministic `sin`/`cos`/`pow`.
  - Seeded RNG only; stable iteration and explicit system ordering.
- Start with constrained `f32` (soft determinism). Fixed-point math is the maintained fallback if cross-platform PvP becomes a requirement; it is not committed now.
- Add a determinism harness in M3: replay a fixed input sequence, hash combat state per tick, and compare across runs, and later across targets. This is an M3 acceptance criterion.
- Cross-platform PvP is out of initial scope but not architecturally blocked. Fixed-point math is the upgrade path if needed.

## Consequences

- Rollback becomes viable on PC first without the ergonomic cost of fixed-point math everywhere.
- The tier boundary must be maintained deliberately; a cosmetic effect accidentally entering the combat tier reintroduces determinism cost and desync risk.
- Soft `f32` determinism is reliable within one platform and binary but not guaranteed across architectures. The harness catches drift early instead of during playtests.
- Swapping to fixed-point later is localized to the simulation math module if `SimScalar` is respected.

## Alternatives Considered

- **Fixed-point math everywhere immediately:** bulletproof, but a large ergonomic cost that fights `glam` and is over-engineered for a PC-first launch.
- **`f64`:** more precision, not more determinism. Rejected.
- **Tolerance-based reconciliation only:** adequate for the environment tier, but insufficient for rollback correctness in the combat tier. Kept for the environment tier.
