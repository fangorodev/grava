# 0001. Workspace and crate boundaries

- **Status:** Accepted
- **Date:** 2026-10-17
- **Supersedes:** none
- **Superseded by:** none

## Context

The repository begins as a single package. Grava needs strict separation between the engine library, game clients, a future editor, and compile-time plugins. WASM and console targets rule out runtime dynamic library loading as a primary extension mechanism.

## Decision

Use a virtual Cargo workspace with `resolver = "3"` and Edition 2024.

Initial crates:

- `crates/grava-engine` — the engine library.
- `crates/grava-client` — the dummy game client binary.

Later crates:

- `crates/grava-editor` — egui editor, depends on `grava-engine`.
- `grava-plugin-*` — compile-time plugins, depend only on the engine's public API.

Dependency direction is strictly:

```text
client -> engine
editor -> engine
plugin -> engine
engine -> platform/core libraries
```

The engine never depends on clients, the editor, or plugins. Plugins never reach into engine internals.

Do not pre-split the engine into renderer, physics, or networking crates. Extract a subsystem crate only when its boundary and API have stabilized.

## Consequences

- Game code cannot accidentally couple to editor internals.
- Plugins are distributed as source crates and compiled into the game.
- Runtime dynamic libraries are not a supported extension path.
- The editor can be developed and tested independently from game clients.
- Every new crate adds Cargo and API maintenance overhead, so extraction is deliberate.

## Alternatives Considered

- **Single package with modules:** simpler initially, but weakens the runtime/editor/plugin boundary and encourages circular coupling.
- **Separate repositories per subsystem:** too much coordination overhead before the APIs exist.
- **Dynamic plugin loading:** incompatible with the primary WASM target and impractical on consoles; also raises safety and versioning problems.
