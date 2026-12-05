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
- Standalone Mermaid diagram sources in `docs/diagrams/` for the architecture layer model, dependency direction, and engine frame/event loop, rendered by `termaid` and referenced from `ARCHITECTURE.md`.

### Changed

- Consolidated target platforms, multiplayer scope, performance targets, and serialization decisions into the planning documents.
- Aligned the ADR front matter in `CONTRIBUTING.md` and the accepted ADRs with the ADR template.

### Removed

- The placeholder README text. The pre-workspace `Cargo.toml` and `src/main.rs` placeholders remain until Module 1.
