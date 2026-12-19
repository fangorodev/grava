# Grava

Grava is a code-first, modular, high-performance 2D pixel-art game engine written in Rust. It targets dense entity interaction, math-driven movement, particles, and real-time multiplayer.

The project has completed its documentation bootstrap and is implementing Module 1: Application Core.

## Status

- Planning documents: complete, with multiplayer and determinism direction recorded in ADR 0009 and ADR 0010.
- Module 1 (application core): implemented on `feat/module-1-app-core`; awaiting review and merge.
- Renderer, ECS, editor, assets, and networking: proposed in the roadmap.

The repository is a virtual Cargo workspace with `crates/grava-engine` (engine library) and `crates/grava-client` (dummy client binary). The client opens a window and logs fixed-tick progress. Rendering, ECS, input, assets, editor, and networking are not implemented yet.

## Documentation

- [`VISION.md`](VISION.md) — product vision, pillars, scope, and non-goals.
- [`ARCHITECTURE.md`](ARCHITECTURE.md) — layers, crate boundaries, runtime/editor split, timing.
- [`ROADMAP.md`](ROADMAP.md) — modules, status, and performance targets.
- [`docs/GLOSSARY.md`](docs/GLOSSARY.md) — shared terminology.
- [`docs/OPEN_QUESTIONS.md`](docs/OPEN_QUESTIONS.md) — unresolved decisions and recommendations.
- [`docs/PLATFORMS.md`](docs/PLATFORMS.md) — platform priority and constraints.
- [`docs/PERFORMANCE.md`](docs/PERFORMANCE.md) — performance budgets and measurement plan.
- [`docs/modules/01-application-core.md`](docs/modules/01-application-core.md) — Module 1 scope and acceptance criteria.
- [`docs/adr/`](docs/adr/) — architecture decision records.
- [`CONTRIBUTING.md`](CONTRIBUTING.md) — branch, review, and Definition of Done workflow.
- [`CHANGELOG.md`](CHANGELOG.md) — notable changes.

## Target Platforms

Priority order:

1. PC (Windows, macOS, Linux)
2. Mobile (iOS, Android)
3. Web (`wasm32-unknown-unknown`)
4. Console (aspirational; requires vendor SDKs)

## Planned Stack

- Windowing/events: `winit`
- Rendering: `wgpu`
- ECS/state: `bevy_ecs`
- Math: `glam`
- Serialization: `bincode` for packed assets, `serde` + `ron`/`toml` for scenes and configuration
- Editor UI: `egui` (editor only)
- WASM clock: `web-time`

## Prerequisites

- Rust with Edition 2024 support (Rust 1.85 or newer).
- For WASM checks: the `wasm32-unknown-unknown` target. With rustup:

```bash
rustup target add wasm32-unknown-unknown
```

Module 1 is compile-checked for WASM; a browser harness is deferred to Module 2.

## Commands

```bash
cargo run -p grava-client
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo check --workspace
cargo check -p grava-engine -p grava-client --target wasm32-unknown-unknown
```

## License

Dual-licensed under either MIT or Apache-2.0, at your option. `LICENSE-MIT` and `LICENSE-APACHE` will be added before public distribution.
