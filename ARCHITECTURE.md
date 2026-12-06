# Grava Architecture

**Status:** Accepted (2026-10-17)

This document describes how Grava is structured and which boundaries must remain stable. Product intent lives in `VISION.md`; module status lives in `ROADMAP.md`; individual decisions live in `docs/adr/`.

## Layer Model

Grava is split into a lightweight runtime and a thin editor:

> Diagram: [`docs/diagrams/layer-model.mmd`](docs/diagrams/layer-model.mmd)
>
> Render with `termaid docs/diagrams/layer-model.mmd`.

1. **Runtime (`grava-engine`)**
   - Owns the game loop, window host, timing, simulation stepping, rendering, ECS integration, input, assets, and platform abstractions.
   - Must be usable without the editor.
2. **Game client (`grava-client`)**
   - A binary crate that implements the game's `GameState` and consumes the engine.
   - Later games may live outside this repository.
3. **Editor (`grava-editor`, later)**
   - An egui-based application that embeds the steppable runtime.
   - Depends on the engine; the engine never depends on the editor.
4. **Plugins (`grava-plugin-*`)**
   - Compile-time extension crates that depend only on the engine's public API.
   - No runtime dynamic library loading: WASM and console targets make it impractical and unsafe as a primary model.

The engine may be split into more crates only when a boundary is proven. Do not pre-split into renderer/physics/networking crates before those subsystems stabilize.

## Target Workspace Layout

```text
Cargo.toml                 # virtual workspace, resolver = "3"
Cargo.lock                 # committed
rust-toolchain.toml        # optional toolchain pin
crates/
  grava-engine/            # library
    src/
      lib.rs
      app/                 # config, engine, frame timing, winit adapter
      game.rs              # GameState and engine-owned frame types
      error.rs             # public engine error
  grava-client/            # binary
    src/main.rs
docs/
  adr/
  modules/
```

The current repository is still the pre-Module-1 placeholder package. Module 1 performs this conversion.

## Dependency Rules

Allowed core dependencies:

- Windowing/events: `winit`
- Rendering: `wgpu`
- State/ECS: `bevy_ecs`
- Math: `glam`
- Serialization: `bincode`
- Editor UI: `egui`

Approved exceptions, with scope:

- `web-time`: WASM clock support (`std::time::Instant` panics on `wasm32-unknown-unknown`).
- `wasm-bindgen`: browser entrypoint/tooling for a later browser harness.
- `serde`, `ron`, `toml`: human-readable scene/prefab and project formats, plus packed asset support. Implementation belongs to the asset/serialization module.

Dependency direction:

> Diagram: [`docs/diagrams/dependency-direction.mmd`](docs/diagrams/dependency-direction.mmd)
>
> Render with `termaid docs/diagrams/dependency-direction.mmd`.

Forbidden:

- Engine depending on client, editor, or plugins.
- Plugins reaching into engine internals.
- Cyclic crate dependencies.
- `Rc<RefCell<T>>` or `Arc<Mutex<T>>` used to bypass ownership design.

## Runtime and Editor Boundary

The runtime must be **steppable**. The editor owns its own winit/egui event loop and drives the runtime; the runtime must not own the process's only event loop.

- Public `Engine` methods use engine-owned types only: `FrameInfo`, `TickInfo`, `WindowMetrics`, `EngineConfig`, `GameState`, `EngineError`.
- Winit types stay inside a private `WinitApp` adapter.
- The client convenience path is `Engine::new(game).run()`.
- The editor path is to construct an `Engine` and call its advance/render/resize/suspend/resume methods from the editor host loop.
- `GameState` stays object-safe so the editor can eventually swap or wrap implementations.

This boundary prevents the editor from becoming a fork of the runtime.

## Time and Simulation

The simulation runs at a fixed 60 Hz. Rendering runs at the display rate.

- Each simulation step receives a fixed `TickInfo`.
- Rendering receives an interpolation alpha in `[0, 1)`.
- Frame time is clamped and the number of catch-up ticks per frame is capped to avoid a spiral of death.
- Suspension resets the clock so suspended time is not simulated.
- Input is captured as per-tick commands for multiplayer, replays, and prediction.
- Simulation code must not read wall-clock time, OS state, or unordered iteration order.
- Multiplayer is P2P-first with a trusted host; the simulation and input model must remain compatible with rollback, host authority, lockstep, and replay. See ADR 0009.

Determinism is bounded (ADR 0010): the combat tier must be reproducible from inputs plus seed, while cosmetic effects are local and unsynchronized. Floating-point results can still differ across platforms and compilers, so combat-tier math uses constrained operations and a determinism harness rather than a global fixed-point requirement.

## Multiplayer Model

Sessions are peer-to-peer with one trusted host; no dedicated server is required. The simulation never sees transport types. Decisions are recorded in ADR 0009 and ADR 0010.

> Diagram: [`docs/diagrams/netcode-model.mmd`](docs/diagrams/netcode-model.mmd)
>
> Render with `termaid docs/diagrams/netcode-model.mmd`.

Three tiers, composed per mode:

| Tier | Model | Networked data |
|---|---|---|
| Combat — players, hitboxes, projectiles, timers, abilities | Deterministic rollback over a full mesh | per-tick input commands only |
| Environment — enemy AI, waves, NPC state | Host-authoritative (trusted peer) | spawn events and authoritative transforms |
| Cosmetic — particles, decorative sprites | Local; never synchronized | none |

- Platform-fighter PvP uses the combat tier only.
- Horde co-op and capture-the-nexus use the combat and environment tiers.
- Cosmetic effects are never part of rollback or synchronization.
- The input layer supports rollback and input-delay lockstep per session over the same tick and command stream.
- A minimal signaling/relay service handles matchmaking and NAT traversal and never simulates.
- Trusted-host cheating and client input tampering are accepted; no anti-cheat guarantee is made.
- Launch scope is 1v1 and 2v2 PvP; larger sessions are validated by network testing.

## Frame and Event Flow

Native and web share the same logical flow:

> Diagram: [`docs/diagrams/engine-loop.mmd`](docs/diagrams/engine-loop.mmd)
>
> Render with `termaid docs/diagrams/engine-loop.mmd`.

Platform strategy:

- Native: `EventLoop::run_app`.
- WASM: `EventLoopExtWebSys::spawn_app`. `run_app` is not available on WASM when the target supports exception handling.
- WASM timing uses `web-time`.
- Browser entrypoint via `wasm-bindgen` is deferred until a renderer exists; Module 1 only requires a WASM compile check.

## Application Lifecycle

`ApplicationHandler` callbacks cannot return `Result`. The adapter stores fatal errors, exits the event loop, and the native `run` path returns them. On web, `spawn_app` returns immediately; startup/runtime errors will be reported through the browser harness once it exists.

Required lifecycle events:

- `resumed`, `suspended` (including redundant/back-to-back events)
- `CloseRequested`, `Destroyed`
- `Resized`, `ScaleFactorChanged`
- `RedrawRequested`
- `AboutToWait`
- `exiting`

## ECS and Gameplay

`bevy_ecs` is the state manager, not a game framework dependency. The engine provides:

- World/state ownership and system scheduling.
- A signal/event bus for entity-to-entity messaging.
- Deterministic-friendly scheduling and iteration for simulation.
- Spatial hashing for dense 2D collision/queries.
- Prefab/scene instantiation and hierarchy composition.

Editor-facing “objects” are prefabs/blueprints. Runtime instances are entities. “Components” are ECS data. “Tags” are marker components or editor badges. See `docs/GLOSSARY.md`.

## Assets and Scenes

- Scenes and prefabs: human-readable, version-control-friendly RON.
- Project configuration: TOML.
- Packed runtime assets: `bincode`.
- The editor writes the same formats the runtime reads; there is no editor-only scene format.
- Formats are versioned; migrations are required before breaking changes.
- Asset protection is packing plus optional obfuscation. No DRM or encryption security guarantee.

## Rendering

Rendering is isolated from simulation and windowing:

- `wgpu` instance/adapter/device/queue.
- Orthographic camera using `glam`.
- Batched sprites and particles.
- Pixel-art sampling and integer scaling policy.
- Tilemap and parallax layers.
- The renderer consumes simulation state and interpolation alpha; it never mutates simulation state.

## UI

- Editor UI: `egui`.
- Runtime UI: separate, lightweight, ECS-driven; planned later.
- Do not use egui as the shipped game's UI stack.

## Platform Constraints

- WASM: single-threaded by default, no filesystem, browser scheduling and networking constraints, `web-time`, `spawn_app`.
- Mobile: suspend/resume lifecycle, touch input, surface recreation, battery/thermal limits.
- Console: aspirational; requires vendor SDKs and NDAs. Do not design public APIs around unavailable console backends.
- PC is the primary development and validation target.

See `docs/PLATFORMS.md`.

## Error Handling and Safety

- Core engine code returns `Result`; no `unwrap`/`panic!` for recoverable failures.
- Public errors are engine-owned types; do not leak winit error types across the API boundary.
- `#![forbid(unsafe_code)]` in engine and client crates unless an ADR explicitly permits otherwise.
- Tests may use `unwrap` and `expect`.

## Scope Discipline

- The runtime does not depend on the editor.
- The editor does not become required to run a game.
- One module is implemented per branch; later modules are not implemented early.
- Architectural decisions require an ADR. Scope changes require updating the active module spec.
- Public API changes follow Semantic Versioning; pre-1.0 breaking changes are allowed but must be documented.

## Related Documents

- `VISION.md`
- `ROADMAP.md`
- `CONTRIBUTING.md`
- `docs/GLOSSARY.md`
- `docs/OPEN_QUESTIONS.md`
- `docs/PLATFORMS.md`
- `docs/PERFORMANCE.md`
- `docs/modules/01-application-core.md`
