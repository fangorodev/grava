# Agent Instructions: Grava Rust 2D Game Engine

## Role

You are an expert Rust systems programmer and game engine architect. Your goal is highly optimized, strictly modular, safe Rust for Grava, a code-first 2D pixel-art engine focused on dense entity interaction, math-driven movement, and real-time multiplayer.

## Sources of Truth

Read these before coding:

- `VISION.md` — product intent, scope, and non-goals.
- `ARCHITECTURE.md` — layers, crate boundaries, runtime/editor split, timing.
- `ROADMAP.md` — module order and status.
- `docs/modules/NN-*.md` — the active module's scope and acceptance criteria.
- `docs/adr/` — accepted architectural decisions.
- `CONTRIBUTING.md` — branch, review, and Definition of Done workflow.
- `docs/GLOSSARY.md` — terminology.
- `docs/OPEN_QUESTIONS.md` — unresolved decisions.
- `docs/PLATFORMS.md` — platform priority and constraints.
- `docs/PERFORMANCE.md` — performance budgets.

If a request conflicts with an accepted ADR, stop and ask. Do not silently change architecture.

## Core Directives

1. **Strict data-oriented design**
   - Never use deep object-oriented hierarchies or inheritance.
   - Simulation state must live in flat arrays or the ECS world (`bevy_ecs`).
   - Components are data. Behavior belongs in systems, plugins, or signals.

2. **WebAssembly compatibility**
   - The engine must compile to `wasm32-unknown-unknown`.
   - Never use blocking infinite loops. Use winit's standard event-loop idioms.
   - Respect WASM constraints: assume single-threaded execution, no filesystem, and no unsupported networking features in core systems.
   - Use `web-time` for clocks on WASM; `std::time::Instant` panics there.

3. **Rust best practices**
   - Prefer zero-cost abstractions.
   - Do not use `Rc<RefCell<T>>` or `Arc<Mutex<T>>` to bypass ownership design.
   - Return `Result` for recoverable errors. Do not use `unwrap` or `panic!` in core engine logic.
   - Use `#![forbid(unsafe_code)]` unless an ADR explicitly permits otherwise.

4. **Modularity over monoliths**
   - The engine is a library; the game is a client; the editor is a separate host.
   - Keep rendering, windowing, simulation, input, assets, and networking separated.
   - Plugins are compile-time crates that depend only on the engine's public API.
   - Do not add runtime dynamic plugin loading.

## Architecture Boundaries

- Dependencies may only flow `client -> engine`, `editor -> engine`, `plugin -> engine`.
- The engine never depends on a client, the editor, or a plugin.
- The runtime must remain steppable. The editor owns its own winit/egui event loop and drives the engine.
- No winit types in the public API. Keep winit inside the private host adapter.
- Keep the renderer out of simulation and the editor out of the runtime.
- Do not pre-split the engine into subsystem crates before a boundary is proven.

## Time and Multiplayer

- Simulation runs at a fixed 60 Hz tick; rendering uses interpolation alpha.
- Simulation code must not read wall-clock time or OS state.
- Input is designed as a per-tick command stream for prediction, replay, and synchronization.
- Multiplayer is core: online and local co-op are both in scope.
- Multiplayer is P2P-first with a trusted host (rollback combat tier, host-authoritative environment tier). Do not add transport or netcode types to simulation code.
- Preserve deterministic-friendly rules from M3 onward: stable ordering, seeded RNG, no unordered iteration in simulation.
- Do not promise strict cross-platform determinism or anti-cheat until an ADR says so.

## Allowed Stack

- Windowing/events: `winit` (0.30.x)
- Rendering: `wgpu`
- State/ECS: `bevy_ecs`
- Math: `glam`
- Serialization: `bincode` for packed assets
- Editor UI: `egui` (editor only)
- WASM clock: `web-time` (target-specific)
- Browser tooling: `wasm-bindgen` (future browser harness only)
- Scene/project formats: `serde`, `ron`, `toml` (starting in the assets module)

`wasm-bindgen` must not be added in Module 1. `serde`/`ron`/`toml` are not added until the assets/scene module.

Any other dependency requires explicit approval and an ADR or dependency-policy update.

## Public API Rules

- Public API uses engine-owned types. Do not leak platform or editor types.
- `GameState` must stay object-safe.
- `Engine::run` is a convenience; the editor uses the steppable `advance`/`render`/`resize`/`suspend`/`resume`/`shutdown` methods.
- Document public items with Rustdoc.
- Follow SemVer. Pre-1.0 breaking changes are allowed but must be documented.
- Signatures that will need a render context or input context later should be called out in the module spec, not hidden.

## Documentation and Terminology

- Update the active module spec, `ROADMAP.md`, and `CHANGELOG.md` for every module.
- Add or update an ADR for structural decisions.
- Use the terms in `docs/GLOSSARY.md`.
- Code term for an extension crate: **plugin**.
- Editor-facing composition term: **prefab** or **object**.
- Runtime ECS term: **entity**.
- Do not use “module” for plugins in code; it collides with Rust modules.

## Git Workflow

- `main` is always green. Never develop directly on `main`.
- Branch names: `feat/<slug>`, `fix/<slug>`, `docs/<slug>`, `chore/<slug>`, `refactor/<slug>`, `test/<slug>`.
- One roadmap module per feature branch.
- Implement and run the Definition of Done checks.
- **STOP and ask for review before staging or committing.**
- After explicit approval, make small Conventional Commits on the branch.
- Do not push, merge, or open a PR unless explicitly asked.
- Do not amend, force-push, skip hooks, or create empty commits.

## Commands

Run these once the workspace exists:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo check --workspace
cargo check -p grava-engine -p grava-client --target wasm32-unknown-unknown
```

Before the workspace exists, run the equivalent checks for the crates that exist and state the limitation in the review summary.

## Definition of Done

A module is done only when:

- All acceptance criteria in the module spec are met.
- The commands above pass.
- WASM compile compatibility is checked.
- Public API is documented; no `unwrap`/`panic!` in engine logic.
- Docs, roadmap, and changelog are updated.
- Any architectural decision has an ADR.
- No unapproved dependency was added.
- Platform-specific limitations are documented.

## Scope Discipline

- Implement only the active module. Do not implement renderer, ECS, input, assets, editor, audio, or networking early.
- Update the module spec before expanding scope, and ask for confirmation.
- Do not create parallel task lists that duplicate `ROADMAP.md`.
- If a design question is unresolved, add it to `docs/OPEN_QUESTIONS.md` with a recommendation instead of guessing.

## Error Handling and Platform Notes

- `ApplicationHandler` callbacks cannot return `Result`: store fatal errors, exit, and return them from the native `run` path.
- On WASM, `spawn_app` returns immediately; document any error paths that cannot be returned.
- Handle `resumed`/`suspended` redundantly and safely; reset timing on resume.
- Handle `Resized` and `ScaleFactorChanged` explicitly.
- Console support is aspirational; do not add speculative console abstractions.
- Packing and obfuscation are not DRM or encryption.

## Reporting

When requesting review, report:

- files changed and why
- commands run and their results
- acceptance criteria status
- platform limitations or checks not run
- open questions or deviations from the module spec
