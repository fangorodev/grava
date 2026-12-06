# Grava Vision

**Status:** Accepted (2026-10-17)

Grava is a code-first, modular, high-performance 2D pixel-art game engine for games built on dense entity interaction, math-driven movement, and real-time multiplayer.

It is not a general-purpose engine. It is deliberately shaped around a specific kind of game:

- Many small entities interacting at once: particles, swarms, destructible tiles, projectiles.
- Entities driven by signals, abilities, and formulas rather than fixed animation trees.
- Fluid character movement where paths, curves, springs, and procedural effects matter.
- Pixel-art presentation with precise scaling, tilemaps, and parallax.
- Real-time multiplayer, both online and local.

## Product Pillars

1. **Data-oriented by default.** Simulation state lives in flat arrays or an ECS world, never in deep object hierarchies.
2. **Code-first, plugin-extensible.** Game and engine behavior is extended through compile-time plugin crates that depend only on the engine's public API. Base engine crates are not edited by game code.
3. **Math-driven gameplay.** Movement, abilities, particles, and paths should be expressible as data plus formulas, with as little framework friction as possible.
4. **Dense-entity performance.** The engine must remain fast with thousands of active sprites and tens of thousands of particles.
5. **Multiplayer from the start.** Fixed-tick simulation, input command buffers, and deterministic-friendly state transitions are architectural requirements, not later add-ons.
6. **Pixel-art fidelity.** Integer scaling, crisp sampling, tilemaps, layers, and animation are first-class concerns.
7. **Minimal editor, maximal inspectability.** The editor is a thin visual layer over code and scene files. It must never become the only way to build a game.

## Workflow

The primary workflow is code-first:

- Game logic, plugins, and systems are written in Rust.
- Scenes, prefabs, tilemaps, and project configuration are stored in version-control-friendly files.
- The editor is used to lay out scenes, paint tiles, compose prefabs, inspect entities, and run the game with a debug panel.
- The runtime can run without the editor. The editor embeds the same steppable runtime.

## Planned Capabilities

### Runtime

- Application lifecycle and windowing on PC, mobile, and web.
- Fixed 60 Hz simulation with variable-rate rendering and interpolation.
- `wgpu` renderer with orthographic camera, sprite batching, and pixel-perfect scaling.
- `bevy_ecs`-based world, systems, and signals.
- Spatial hashing and collision suitable for dense 2D scenes.
- Input mapping for keyboard, mouse, touch, and later gamepad; multiple local players.
- Tilemap rendering, collision layers, and visibility layers.
- Parallax and animated backgrounds.
- Runtime UI separate from the editor UI.
- Scene/prefab serialization and packed runtime assets.
- Online and local multiplayer, with a deterministic-friendly simulation model.
- Audio and save/load are planned domains; their technology choices are still open.

### Editor

- Minimal egui-based UI.
- Scene tree with object hierarchy and prefab composition.
- Component/plugin presence shown as tags on the selected object.
- Multi-instance handling for repeated objects.
- Visual scene layout for tiles, game objects, and UI.
- Tilemap painter with collision/visibility layer editing.
- Parallax/background authoring.
- Run-the-game mode with a debugging panel.

### Platform and Distribution

Priority order:

1. PC (Windows, macOS, Linux)
2. Mobile (iOS, Android)
3. Web (`wasm32-unknown-unknown`)
4. Console (aspirational; requires vendor SDKs and NDAs)

Assets are packed for distribution. Optional obfuscation may be added, but Grava makes no DRM or encryption security claims.

## Multiplayer

Multiplayer is a core requirement:

- Both online real-time and local co-op/same-device play are in scope.
- The simulation runs at a fixed 60 Hz tick rate with render interpolation.
- Input is captured as per-tick commands so it can be buffered, predicted, replayed, or synchronized.
- Multiplayer is P2P-first with a trusted host: a deterministic rollback combat tier for players and a host-authoritative environment tier for enemy AI and waves. A dedicated server is an optional future host, not a different model. See ADR 0009.
- Determinism is bounded to the combat tier; cosmetic effects are simulated locally. See ADR 0010.

## Performance Baseline

Initial targets, to be validated and revised with benchmarks:

- 60 FPS.
- Logical resolution between 960x540 and 1280x720, with flexible pixel-perfect scaling.
- At least 5,000 active sprites.
- At least 25,000 active particles.
- At least 1,000 active AI agents/enemies.

Detailed budgets and measurement methodology live in `docs/PERFORMANCE.md`.

## Non-Goals

- 3D rendering or a general-purpose 3D engine.
- Runtime dynamic plugin loading as the primary extension model.
- A node-graph visual scripting system as the primary gameplay workflow.
- DRM, anti-cheat guarantees, or “encrypted” assets presented as security.
- Console SDK integration in the near term.
- Using the editor's egui UI as the shipped game's runtime UI.
- Supporting arbitrary game genres outside the dense-entity, real-time 2D focus.

## Success Criteria

Grava succeeds when a developer can:

1. Clone the engine, create a game client, and run a pixel-art scene on PC.
2. Author scenes and tilemaps in files and in the editor without fighting the format.
3. Simulate thousands of entities and tens of thousands of particles at 60 FPS.
4. Add a new engine capability as a plugin without forking base engine crates.
5. Run the same simulation logic with local and online multiplayer.
6. Export to PC, mobile, and web from the same project.
7. Read generated API docs, module specs, ADRs, and a changelog that explain how the engine works and why it changed.

## Related Documents

- `ARCHITECTURE.md` — how the engine is structured.
- `ROADMAP.md` — modules, status, and acceptance criteria.
- `docs/GLOSSARY.md` — shared terminology.
- `docs/OPEN_QUESTIONS.md` — unresolved decisions and recommendations.
- `docs/PLATFORMS.md` — platform constraints and priority.
- `docs/PERFORMANCE.md` — performance budgets.
