# Grava Roadmap

**Status:** Active (2026-10-17)

This is the high-level module plan. Detailed scope and acceptance criteria live in `docs/modules/`. Architectural decisions live in `docs/adr/`. Update this file when a module starts or finishes.

## Status Legend

- **Proposed:** direction agreed, no implementation started.
- **Planned:** module spec written and ready to start.
- **In progress:** active branch or implementation.
- **Blocked:** waiting on a decision or dependency.
- **Done:** merged to `main`, acceptance criteria met, docs/changelog updated.

## Milestones

| ID | Module | Status | Branch / spec |
|---|---|---|---|
| M0 | Documentation bootstrap | In progress | `docs/bootstrap` |
| M1 | Application core | Planned | `feat/module-1-app-core` — `docs/modules/01-application-core.md` |
| M2 | Renderer abstraction | Proposed | spec not written |
| M3 | Simulation core | Proposed | spec not written |
| M4 | Input and local multiplayer | Proposed | spec not written |
| M5 | Assets, scenes, and serialization | Proposed | spec not written |
| M6 | Tilemaps, parallax, and backgrounds | Proposed | spec not written |
| M7 | Runtime UI and audio | Proposed | spec not written |
| M8 | Editor | Proposed | spec not written |
| M9 | Online multiplayer | Proposed | spec not written |
| M10 | Export and platform hardening | Proposed | spec not written |

Documentation and changelog updates are continuous across every module.

## Module Summaries

### M0 — Documentation bootstrap

Establish the source-of-truth documents, terminology, roadmap, module specs, ADR process, contribution workflow, platform constraints, and performance budgets. No engine code.

### M1 — Application core

- Convert the repository to a Cargo workspace.
- Engine library + dummy client binary.
- Winit host adapter with a steppable engine.
- Fixed 60 Hz simulation stepping with interpolation alpha.
- `GameState` lifecycle.
- Native lifecycle events and WASM compile check.
- No renderer, ECS, input mapping, assets, editor, or networking transport.

### M2 — Renderer abstraction

- `wgpu` initialization and surface lifecycle.
- WGSL shader pipeline.
- Orthographic camera (`glam`).
- Batched sprite rendering.
- Pixel-art scaling and sampling policy.
- Resize, scale factor, mobile suspend/resume surface handling.
- Initial rendering benchmarks against the performance budgets.

### M3 — Simulation core

- `bevy_ecs` world and system scheduling.
- Deterministic-friendly iteration and system ordering.
- Signal/event bus for entity messaging.
- Spatial hashing and dense 2D collision.
- Prefab/entity hierarchy and composition.
- Tick input queue and command abstraction, even before networking exists.
- Simulation benchmarks for sprites, particles, and AI agents.

### M4 — Input and local multiplayer

- Keyboard, mouse, and touch input.
- Action mapping with pressed/released/held states.
- Multiple local players and device assignment.
- Per-tick input commands feeding the simulation.
- Gamepad support is planned here or immediately after; its crate choice is open.

### M5 — Assets, scenes, and serialization

- RON scene/prefab format with TOML project configuration.
- `bincode` packed runtime assets.
- Asset import pipeline and pack format/versioning.
- Scene save/load and migrations.
- Replay-ready serialization of inputs and initial state.
- Approve `serde`, `ron`, and `toml` as dependencies at this point.

### M6 — Tilemaps, parallax, and backgrounds

- Tilemap import from pixel-art sources.
- Collision and visibility layers.
- Scene painting support in the editor.
- Parallax and animated backgrounds.
- Tilemap rendering and culling.

### M7 — Runtime UI and audio

- Lightweight ECS-driven runtime UI, separate from egui.
- Interactable and non-interactable UI elements.
- Audio subsystem selection and implementation.
- Font/text pipeline.

### M8 — Editor

- egui overlay on the renderer.
- Scene tree and prefab hierarchy.
- Component/plugin tags on selected objects.
- Multi-instance handling.
- Tilemap painter and layer editing.
- UI layout authoring.
- Run-the-game mode with a debugging panel.
- Editor never becomes required to run a game.

### M9 — Online multiplayer

- Implement the P2P model from ADR 0009: deterministic rollback combat tier and host-authoritative environment tier.
- Transport selection for native and WASM; transport stays swappable and out of simulation types.
- Minimal signaling/relay service for matchmaking and NAT traversal.
- Client prediction of the local player; snapshot/command serialization, late join, reconnect.
- Deterministic replay harness and desync detection (M3 foundation).
- Input-delay lockstep as a per-session fallback over the same input layer.
- Dedicated-server hosting as an optional additional host, not a simulation fork.
- Local multiplayer remains supported.

### M10 — Export and platform hardening

- PC packaging.
- Mobile lifecycle, touch, and device builds.
- Web build and browser harness.
- Asset packing and optional obfuscation.
- Performance and memory audits on target platforms.
- Console feasibility assessment only; no SDK integration is promised.

## Initial Performance Targets

| Metric | Target |
|---|---|
| Frame rate | 60 FPS |
| Logical resolution | 960x540 to 1280x720, flexible pixel-perfect scaling |
| Active sprites | at least 5,000 |
| Active particles | at least 25,000 |
| Active AI agents/enemies | at least 1,000 |
| Simulation tick | fixed 60 Hz |
| Render rate | display rate, interpolated |

These are validation targets, not guarantees. Web and mobile budgets will be set after the renderer exists. See `docs/PERFORMANCE.md`.

## Decisions Locked In

- Fixed 60 Hz simulation with render interpolation.
- Multiplayer is core: online and local co-op.
- Multiplayer is P2P-first with a trusted host; deterministic rollback combat tier plus host-authoritative environment tier. A dedicated server is an optional host, not a different model (ADR 0009).
- Determinism is bounded to the combat tier; cosmetic effects are local and never synchronized (ADR 0010).
- Human-readable RON scenes, TOML project config, `bincode` asset packs.
- egui is editor-only; runtime UI is separate.
- Compile-time plugins, not runtime dynamic libraries.
- Console is aspirational; asset packing is not DRM.
- WASM is compile-checked from M1 and becomes runnable when rendering exists.

## Open Decisions

See `docs/OPEN_QUESTIONS.md`. The highest-impact open items are:

- Rollback window sizing and worst-link handling (M9 details).
- Signaling/relay service selection (M9).
- Cross-platform PvP and the fixed-point upgrade path (deferred; ADR 0010).
- Runtime UI implementation.
- Audio crate and architecture.
- Gamepad support timing.
- Console feasibility.
