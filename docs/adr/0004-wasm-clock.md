# 0004. WASM clock uses web-time

- **Status:** Accepted
- **Date:** 2026-10-17
- **Supersedes:** none
- **Superseded by:** none

## Context

The engine needs a monotonic clock for frame timing. On `wasm32-unknown-unknown`, `std::time::Instant::now()` panics. Winit already depends on `web-time` internally, but transitive dependencies cannot be used directly in Rust code.

## Decision

- Add `web-time = "1.1"` as a target-specific dependency for `wasm32`.
- Use `web_time::Instant` on `wasm32` and `std::time::Instant` elsewhere, behind a small internal alias in the frame-timing module.
- Keep `std::time::Duration` everywhere.
- Make the frame clock testable by injecting timestamps; do not call `Instant::now()` inside the accumulator algorithm.
- Re-export no clock types from the public API in Module 1.

## Consequences

- WASM timing works instead of panicking.
- The dependency footprint on native is unchanged because the dependency is target-specific.
- Clock injection keeps fixed-timestep behavior unit-testable.
- If the engine later needs a different browser timing source, only the internal alias changes.

## Alternatives Considered

- **`std::time::Instant` everywhere:** correct on native, panics on WASM; rejected.
- **`web-sys`/`js-sys` directly:** lower-level and more verbose than `web-time`; not justified.
- **The `instant` crate:** older API approximation; `web-time` matches `std::time` semantics and is already in winit's dependency graph.
- **No browser support:** contradicts the platform goals.
