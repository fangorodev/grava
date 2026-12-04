# Glossary

**Status:** Accepted (2026-10-17)

Use these terms consistently in code, docs, issues, and editor UI.

## Core Runtime

**Entity**
: A lightweight runtime identifier. An entity is not an object with behavior or inheritance; behavior comes from systems and data.

**Component**
: Data attached to an entity in the ECS world. Components should be plain data, not deep object graphs. Do not use the word “component” for editor modules or engine plugins.

**System**
: A function or set of logic that reads and writes components in the ECS world.

**World**
: The ECS container holding entities, components, and resources.

**Resource**
: Global or singleton data stored in the ECS world and accessed by systems.

**Signal**
: A message emitted by a system or entity and consumed by other systems, AI behaviors, UI, or abilities. Signals are the engine's entity-to-entity messaging mechanism.

**Tag**
: A marker component or editor badge indicating that an entity/prefab has a capability or plugin-defined property. Tags carry no behavior by themselves.

**Tick**
: One fixed simulation step. Grava plans for a fixed 60 Hz simulation tick.

**Fixed timestep**
: A simulation loop that advances by a constant delta (1/60 s) regardless of render rate.

**Interpolation alpha**
: A value in `[0, 1)` describing how far the render frame is between two simulation ticks. Used to interpolate visual state without mutating simulation state.

**Render frame**
: One presentation frame. Its rate is display-dependent and may differ from the simulation tick rate.

**Input command**
: A serializable input action or set of actions associated with a specific simulation tick. Used for prediction, replays, and multiplayer synchronization.

**Replay**
: A reproducible stream of initial state plus tick-indexed input commands.

**Determinism**
: The property that the same initial state and inputs produce the same simulation result. Grava currently requires deterministic-friendly design but has not fixed a strict cross-platform strategy.

## Authoring and Content

**Prefab**
: A named, reusable composition of components and child prefabs. The editor presents prefabs as “objects.” A prefab can be instantiated many times.

**Object**
: Editor-facing term for a prefab or an instance in a scene. In runtime code, use **entity** or **prefab instance**, not “object.”

**Scene**
: A saved collection of entities/prefabs, tilemaps, backgrounds, and scene-level settings.

**Scene tree**
: The hierarchical editor view of prefab instances and their children. The runtime may represent the same relationships through ECS hierarchy components.

**Project**
: The developer's game-specific configuration, assets, plugins, and scenes.

**Tilemap**
: A grid of tile references with associated collision and visibility layers.

**Layer**
: A named grouping for rendering order, collision filtering, or visibility. Do not use “layer” for engine architecture layers; use “engine layer” or “runtime/editor” in those contexts.

**Parallax**
: A background rendered at a different apparent scroll rate from the main scene. May be animated.

**Particle**
: A small, short-lived entity or data record used for visual effects. Particles may be simulated in dense batches outside the normal ECS update path if profiling requires it.

**AI agent**
: A computer-controlled entity driven by signals, state, and/or behavior logic. “AI agents” in performance discussions means active enemies, bots, or similar simulation entities.

## Engine Structure

**Runtime**
: The part of the engine that runs the game: loop, simulation stepping, rendering, input, assets, and platform services.

**Editor**
: The egui-based tool that edits scenes, prefabs, tilemaps, UI, and debug views. The editor embeds the runtime and is not required to run a game.

**Engine plugin**
: A compile-time crate that extends the engine through its public API. Use **plugin** in code (`GravaPlugin`, `grava-plugin-*`). “Module” may be used informally in product documentation, but never as a Rust identifier for this concept.

**Module**
: A roadmap milestone (for example, Module 1: Application Core) or a Rust module. Never use it to mean a plugin in code. Prefer “roadmap module” or “Rust module” when ambiguity is possible.

**Base engine**
: The engine crates maintained as part of Grava itself. Game code and plugins depend on their public APIs and do not edit them.

**Game client**
: A binary crate that implements `GameState` and consumes the engine. The engine is a library; the game is a client.

**Host adapter**
: The layer that connects the steppable engine to a platform event loop. The winit adapter is private; the editor provides its own host loop.

**Steppable**
: A runtime that can be advanced explicitly (`advance`, `render`, `resize`, `suspend`, `resume`) by an external host, instead of owning the process event loop.

## Multiplayer

**Local multiplayer**
: Multiple players sharing one device and input source set.

**Online multiplayer**
: Players connected over a network.

**Authority**
: Which peer or server owns the authoritative simulation state.

**Server-authoritative**
: A server runs the authoritative simulation; clients send inputs and receive state corrections.

**Client prediction**
: A client simulates ahead of the server's confirmed state to reduce perceived latency.

**Reconciliation**
: Correcting a client's predicted state against authoritative server state.

**Lockstep**
: Peers advance the simulation only when all required inputs for a tick are available. Requires strict determinism or tolerant synchronization.

**Rollback**
: Re-simulating past ticks after receiving delayed input or corrections. Not yet committed to; depends on the authority model.

## Assets and Distribution

**Asset**
: A file consumed by the game: textures, tilemaps, audio, fonts, scenes, prefabs, data.

**Asset pack**
: A `bincode`-packed collection of runtime assets for distribution.

**Packing**
: Bundling assets into a runtime archive. Packing is not encryption.

**Obfuscation**
: Optional, best-effort difficulty for casual inspection. Not a security or DRM guarantee.

**DRM**
: Digital rights management. Out of scope.
