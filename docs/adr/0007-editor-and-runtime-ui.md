# 0007. egui is editor-only; runtime UI is separate

- **Status:** Accepted
- **Date:** 2026-10-17
- **Supersedes:** none
- **Superseded by:** none

## Context

`egui` is the selected editor UI stack. It is immediate-mode, convenient, and well integrated with winit/wgpu. Shipped games need a lightweight, controllable UI that fits the pixel-art presentation, consumes simulation input, and can be optimized alongside the renderer.

Using egui for the runtime would couple the game's UI to editor tooling, add overhead, and blur the runtime/editor boundary.

## Decision

- `egui` is used only by the editor and debugging overlays.
- The shipped game's runtime UI is a separate, engine-owned system.
- The runtime UI will be a lightweight, ECS-driven retained UI, planned and implemented in M7. Layout, text shaping, and focus details remain open.
- No egui types may enter the engine's public runtime API or simulation code.
- Runtime UI consumes engine-owned input commands/events, not editor input.

## Consequences

- The runtime UI subsystem needs its own design and implementation.
- The editor can evolve independently of the game UI.
- The engine avoids an immediate-mode UI dependency in shipped games.
- Text/font handling is shared infrastructure, but editor and runtime may use different rendering paths.

## Alternatives Considered

- **egui for both editor and runtime:** fastest path to UI, but heavier, visually inconsistent with pixel art, and couples runtime to editor tooling.
- **Defer runtime UI entirely:** acceptable for early modules, but the architecture must reserve the boundary now. The boundary is reserved; implementation remains deferred.
