# Performance Budgets

**Status:** Initial targets (2026-10-17)

These are validation targets, not guarantees. They exist so renderer, ECS, and collision decisions can be judged against concrete numbers instead of “many objects.”

## Baseline Targets

| Metric | Target | Notes |
|---|---|---|
| Frame rate | 60 FPS | 16.67 ms per render frame |
| Logical resolution | 960x540 to 1280x720 | Flexible pixel-perfect scaling |
| Active sprites | at least 5,000 | Visible, batched, animated/moving |
| Active particles | at least 25,000 | Visible, simulated in dense batches |
| Active AI agents/enemies | at least 1,000 | Active behavior/signal processing |
| Simulation rate | fixed 60 Hz | Interpolated rendering |

PC is the primary benchmark target. Web and mobile budgets are provisional until M2 benchmarks exist. A starting assumption is 25% of desktop entity counts on web and mobile, but this must be measured rather than assumed.

## Budget Breakdown

The 16.67 ms frame budget is split between:

- Simulation: fixed ticks, systems, AI, collision, particles.
- Rendering: culling, batching, draw submission, GPU time.
- Editor/overlays: only when the editor is running; not part of shipped-game budgets.
- Platform overhead: windowing, input, audio, asset streaming.

Do not optimize one subsystem by moving unbounded work into another. Record CPU and GPU time separately.

## Benchmark Scenarios

Initial synthetic scenarios, to be implemented in M2/M3:

1. **Sprite field:** 5,000 animated sprites moving and changing frame.
2. **Particle burst:** 25,000 particles with position/velocity updates and rendering.
3. **AI swarm:** 1,000 agents reading signals and updating simple steering/state.
4. **Dense collision:** many overlapping AABBs with spatial hashing.
5. **Mixed scene:** sprites, particles, AI, tilemap, parallax, and UI together.

Each benchmark should record:

- entity counts
- simulation time
- render time
- total frame time
- memory usage
- backend, resolution, and hardware
- release/debug profile

## Pixel-Art Scaling

- Prefer integer scaling when the window size allows it.
- Use nearest-neighbor sampling for pixel art unless a game explicitly opts into filtering.
- Letterbox or pillarbox rather than non-integer stretching by default.
- The logical resolution range is a starting point, not a hard engine limit; games may choose other logical sizes.

## Measurement Rules

- Use release builds for target measurements.
- Disable debug assertions unless measuring their cost intentionally.
- Report the exact hardware and OS.
- Measure with a fixed simulation tick and interpolation enabled.
- Do not compare benchmarks with different entity counts or resolutions.

## Open Items

- Web and mobile budgets.
- Memory budgets per platform.
- GPU memory budget for texture atlases.
- Maximum particle count under mobile thermal limits.
- Rendering backend support matrix.
- Benchmark harness location and automation.

See `docs/OPEN_QUESTIONS.md` for decision tracking.
