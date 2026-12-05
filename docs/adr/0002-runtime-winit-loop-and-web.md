# 0002. Runtime hosting, winit loop, and web entrypoint

- **Status:** Accepted
- **Date:** 2026-10-17
- **Supersedes:** none
- **Superseded by:** none

## Context

Grava has two hosts:

- A game client that wants a simple `Engine::new(game).run()` path.
- A future egui editor that must own its own winit/egui event loop and drive the runtime.

Winit 0.30 uses `ApplicationHandler` and allows only one event loop per process. On WASM, `run_app` is unavailable when the target supports exception handling; `EventLoopExtWebSys::spawn_app` returns immediately instead.

## Decision

- The engine exposes a **steppable** `Engine` with engine-owned methods: `advance`, `render`, `resize`, `suspend`, `resume`, `shutdown`.
- `Engine::run(self)` is a convenience that creates the winit event loop and a private `WinitApp` adapter.
- `WinitApp` implements `ApplicationHandler` and owns the window, window metrics, suspended flag, and the engine.
- Winit types remain private. No winit type appears in the public API.
- Window creation happens in `resumed`; duplicate resumes are ignored for window creation.
- Native uses `EventLoop::run_app`; WASM uses `EventLoopExtWebSys::spawn_app`.
- Module 1 is compile-check-only for WASM. A browser harness and `wasm-bindgen` entrypoint are deferred to M2.
- `ApplicationHandler` callbacks cannot return `Result`; the adapter stores fatal errors, exits the loop, and the native `run` path returns them.
- On web, `spawn_app` returns immediately, so post-start errors cannot be returned from `run`; this limitation is documented and will be addressed by the browser harness.
- Lifecycle handling includes `CloseRequested`, `Resized`, `ScaleFactorChanged`, `RedrawRequested`, `Destroyed`, `Suspended`, `Resumed`, and `exiting`.

## Consequences

- The editor can embed the runtime without forking it.
- The game client keeps a small entrypoint.
- The engine owns platform event translation, not the game.
- Public API evolution is independent of winit versions.
- WASM runtime validation must wait for the browser harness, but compile compatibility is enforced from M1.

## Alternatives Considered

- **Engine owns the event loop unconditionally:** simple for games, but blocks editor embedding and makes the runtime hard to test.
- **Expose winit events directly to `GameState`:** couples gameplay to a platform crate and complicates the editor and replay/input design.
- **Use `run_app` on WASM:** not available when exception handling is enabled; `spawn_app` is the reliable path.
