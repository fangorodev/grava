# 0003. Fixed-timestep simulation and determinism posture

- **Status:** Accepted
- **Date:** 2026-10-17
- **Supersedes:** the earlier provisional variable-dt-only loop plan
- **Superseded by:** 0009 and 0010 (authority and determinism only; the fixed-timestep decision stands)

## Context

Multiplayer is a core requirement, both online and local. The engine targets dense entity interaction, particles, and math-driven movement. Variable delta-time loops are simple but produce different integration results at different frame rates, complicate replays and prediction, and make multiplayer synchronization fragile.

The authority model is not fixed yet. Server-authoritative prediction and deterministic lockstep must both remain possible.

## Decision

- The simulation runs at a fixed 60 Hz tick rate.
- Rendering runs at the display rate and receives an interpolation alpha in `[0, 1)`.
- Per rendered frame, the engine accumulates clamped real time and executes zero or more fixed ticks.
- Loop parameters are configurable:
  - `simulation_hz` (default 60)
  - `max_frame_delta` (default 100 ms)
  - `max_ticks_per_frame` (default 5)
- If the catch-up cap is reached, excess accumulated time is discarded to prevent a spiral of death.
- `TickInfo.delta` is constant. Simulation code must not read wall-clock time or OS state.
- Simulation elapsed time is accumulated from executed ticks, not wall-clock time.
- Suspension resets the clock and accumulator.
- Input is designed to become a per-tick command stream, enabling prediction, replays, and lockstep later.
- Deterministic-friendly rules apply from M3 onward: stable iteration order, explicit RNG seeds, no unordered-map iteration in simulation, no platform-dependent branching in simulation logic, and explicit system ordering.
- The authority model remains open. Do not add transport or netcode types to simulation code.

## Consequences

- Gameplay math is consistent across render rates.
- Rendering must interpolate or accept fixed-tick visual stepping.
- CPU catch-up is bounded; sustained low frame rates slow the simulation instead of freezing or spiraling.
- Replays and multiplayer synchronization have a viable foundation.
- Strict cross-platform determinism is not yet guaranteed. Floating-point divergence remains an open risk, especially between native and WASM.

## Alternatives Considered

- **Variable dt only:** simplest, but rejected now that multiplayer is core.
- **Fixed 30 Hz:** cheaper for large swarms, but adds latency and interpolation error for fluid action games.
- **Commit to lockstep immediately:** too early; the authority model and game genres are not settled.
