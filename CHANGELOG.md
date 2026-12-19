# Changelog

All notable changes to Grava are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html) once versioned releases begin.

## [Unreleased]

### Added

- Product vision, architecture boundaries, roadmap, glossary, open questions, platform constraints, and performance budgets.
- Per-module specification format, starting with Module 1 (Application Core).
- Architecture Decision Records for workspace layout, runtime/winit hosting, fixed-timestep simulation, WASM clock, scene/asset formats, multiplayer direction, editor/runtime UI, and console/asset protection.
- Contribution workflow with branch naming, review-before-commit, Definition of Done, and dependency policy.
- README with project status and documentation map.
- Standalone Mermaid diagram sources in `docs/diagrams/` for the architecture layer model, dependency direction, engine frame/event loop, and netcode model, rendered by `termaid` and referenced from `ARCHITECTURE.md`.
- ADR 0009 (P2P-first multiplayer: rollback combat tier and host-authoritative environment tier) and ADR 0010 (bounded determinism).
- Virtual Cargo workspace with `grava-engine` (library) and `grava-client` (dummy client binary).
- Steppable `Engine` API with `EngineConfig`, `WindowConfig`, `WindowMetrics`, `TickInfo`, `FrameInfo`, `GameState`, and `EngineError`.
- Fixed 60 Hz simulation stepping with interpolation alpha, frame-delta clamping, catch-up cap with excess-time discarding, and suspend/resume clock resets.
- Private winit host adapter handling native lifecycle events, window resize/DPI changes, and WASM `spawn_app` compile compatibility.
- `web-time`-based clock on WASM and unit tests for timing, configuration, errors, and engine callbacks.
- GitHub Actions CI workflow running formatting, clippy, tests, workspace checks, and the WASM compile check.

### Changed

- Converted the repository to a virtual Cargo workspace; added `winit` and the target-specific `web-time` dependency.
- Consolidated target platforms, multiplayer scope, performance targets, and serialization decisions into the planning documents.
- Aligned the ADR front matter in `CONTRIBUTING.md` and the accepted ADRs with the ADR template.
- Resolved multiplayer authority/topology, determinism, licensing, and remote-hosting decisions in `docs/OPEN_QUESTIONS.md`; updated `ARCHITECTURE.md`, `VISION.md`, `ROADMAP.md`, and `README.md` to match.
- Updated Module 1 documentation, roadmap status, and README for the new workspace.

### Removed

- The placeholder README text.
- The pre-workspace root `Cargo.toml` package and `src/main.rs` placeholder.
