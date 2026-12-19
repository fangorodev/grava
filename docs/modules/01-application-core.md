# Module 1 — Application Core

- **Status:** In progress
- **Branch:** `feat/module-1-app-core`
- **Depends on:** M0 documentation bootstrap
- **Blocks:** M2 renderer, M3 simulation core

## Goal

Create the Rust workspace and the minimal, steppable application core:

- Engine library crate and dummy game client binary.
- Winit host adapter.
- Fixed 60 Hz simulation stepping with interpolation alpha.
- `GameState` lifecycle.
- Native lifecycle handling.
- WASM compile compatibility.

This module establishes the contracts that the renderer, editor, and multiplayer systems will build on. It does not implement rendering or gameplay.

## Non-Goals

Do not add or implement:

- `wgpu`, shaders, cameras, sprites, or any rendering.
- `bevy_ecs`, components, systems, signals, or spatial hashing.
- Input mapping, actions, or per-tick command queues beyond the timing contract.
- Asset loading, scene serialization, tilemaps, parallax, or UI.
- Editor or egui.
- Audio.
- Networking transport or netcode.
- Browser entrypoint or `wasm-bindgen`.
- Runtime dynamic plugin loading.

## Workspace

Convert the repository to a virtual workspace:

```text
Cargo.toml                 # [workspace], resolver = "3"
Cargo.lock                 # committed
crates/
  grava-engine/            # library
    Cargo.toml
    src/lib.rs
    src/app/{mod.rs,config.rs,engine.rs,frame.rs,winit_app.rs}
    src/game.rs
    src/error.rs
  grava-client/            # binary
    Cargo.toml
    src/main.rs
```

Remove the root `src/main.rs` placeholder. Both crates use Edition 2024. Add `#![forbid(unsafe_code)]` to the engine and client crates.

## Dependencies

Engine:

```toml
winit = "0.30.13"

[target.'cfg(target_arch = "wasm32")'.dependencies]
web-time = "1.1"
```

Client: path dependency on `grava-engine`.

No other dependencies in this module. `wasm-bindgen` is approved for a later browser harness and must not be added now.

## Public API

No winit types may appear in the public API. Winit is confined to the private host adapter.

```rust
pub struct EngineConfig {
    pub window: WindowConfig,
    pub simulation_hz: u32,          // default 60
    pub max_frame_delta: Duration,   // default 100 ms
    pub max_ticks_per_frame: u32,    // default 5
}

pub struct WindowConfig {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub resizable: bool,
}

#[non_exhaustive]
pub struct WindowMetrics {
    pub physical_size: [u32; 2],
    pub logical_size: [f32; 2],
    pub scale_factor: f64,
}

#[non_exhaustive]
pub struct TickInfo {
    pub delta: Duration,
    pub index: u64,
    pub elapsed: Duration,
}

#[non_exhaustive]
pub struct FrameInfo {
    pub alpha: f32,
    pub tick_index: u64,
    pub simulation_elapsed: Duration,
    pub render_frame: u64,
}

pub trait GameState {
    fn update(&mut self, _tick: &TickInfo) {}
    fn render(&mut self, _alpha: f32) {}
    fn on_resize(&mut self, _metrics: WindowMetrics) {}
    fn on_suspend(&mut self) {}
    fn on_resume(&mut self) {}
    fn on_exit(&mut self) {}
}

pub enum EngineError {
    InvalidConfig(String),
    EventLoop(String),
    Window(String),
}

impl<G: GameState> Engine<G> {
    pub fn new(game: G) -> Self;
    pub fn with_config(config: EngineConfig, game: G) -> Self;

    pub fn advance(&mut self) -> FrameInfo;
    pub fn render(&mut self, frame: &FrameInfo);
    pub fn resize(&mut self, metrics: WindowMetrics);
    pub fn suspend(&mut self);
    pub fn resume(&mut self);
    pub fn shutdown(&mut self);

    pub fn run(self) -> Result<(), EngineError>;
}
```

Notes:

- `GameState` must remain object-safe.
- `Engine::new` and `with_config` are infallible; validation happens in `run` or can be checked explicitly.
- `advance` runs zero or more fixed simulation ticks and returns render information. The editor and the winit adapter both use it.
- `run` is a convenience for game clients and owns the winit event loop. The editor will not use it.
- `render` will gain a render context in Module 2; the signature change is an accepted pre-1.0 API change.
- `EngineError` must not expose winit error types. Convert internal errors to owned strings or another engine-owned representation.

## Timing Contract

- Simulation rate defaults to 60 Hz (`1/60 s` per tick).
- `advance` accumulates real elapsed time, clamped to `max_frame_delta`.
- It runs at most `max_ticks_per_frame` simulation ticks per call.
- If the catch-up cap is reached, discard excess accumulated time rather than letting it grow without bound.
- `alpha = accumulator / fixed_delta`, clamped to `[0, 1)`.
- The first frame produces no synthetic tick and `alpha = 0`.
- On suspend or resume, reset the clock and accumulator so paused time is not simulated.
- `TickInfo.delta` is constant. Simulation code must not read wall-clock time.
- `TickInfo.elapsed` is simulation time, not wall-clock time.
- Use `web_time::Instant` on `wasm32` and `std::time::Instant` elsewhere.
- The clock must be testable by injecting timestamps; do not hard-code `Instant::now()` inside the accumulator algorithm.

Fixed-timestep design is recorded in ADR 0003. Multiplayer is core, but this module does not implement networking.

## Winit Host Behavior

The private `WinitApp<G>` adapter implements `ApplicationHandler` and owns the `Engine`, window, metrics, and suspended flag.

- `resumed`: create the window if absent; guard duplicate resumes; update metrics; reset clock; call `engine.resume()`; request redraw.
- `about_to_wait`: request redraw while the window exists and the app is not suspended.
- `window_event`:
  - `CloseRequested`: exit the event loop.
  - `Resized`: update metrics and call `engine.resize`.
  - `ScaleFactorChanged`: update metrics and call `engine.resize`.
  - `RedrawRequested`: `let frame = engine.advance(); engine.render(&frame);`
  - `Destroyed`: drop the window handle.
- `suspended`: set suspended, call `engine.suspend()`.
- `exiting`: call `engine.shutdown()`.
- `ControlFlow::Poll`.
- Window creation uses the configured title, logical size, and resizability. On web, request canvas append via winit's web window attributes extension.
- Window creation failure stores an `EngineError`, exits the event loop, and is returned by `run` on native.
- On WASM, `spawn_app` returns immediately; startup errors after spawning cannot be returned from `run`. Document this limitation.

Native path: `EventLoop::new()` then `run_app`.

WASM path: `EventLoop::new()` then `EventLoopExtWebSys::spawn_app` under `cfg(target_arch = "wasm32")`. Do not add a browser entrypoint in this module.

## Client Requirements

The dummy client:

- Implements `GameState`.
- Logs the fixed tick index and simulation time every 60 ticks.
- Does not use wall-clock time for gameplay logic.
- Returns `Result<(), grava_engine::EngineError>` from `main`.
- Opens the window and exits cleanly on close.

## Tests

Unit tests must cover:

- First `advance` produces no tick and alpha 0.
- A frame shorter than one tick produces zero ticks and an alpha in `[0, 1)`.
- A frame equal to several ticks produces the expected number of ticks and remainder alpha.
- `max_frame_delta` clamping.
- `max_ticks_per_frame` cap and excess-time discarding.
- Simulation elapsed time accumulates only from executed fixed ticks.
- Resume resets the clock and accumulator.
- Config defaults and validation.
- `EngineError` display output.

Winit event dispatch itself is not unit-tested in this module. Keep the timing accumulator separate from the adapter so it is testable without a window.

## Acceptance Criteria

- [x] Workspace exists with `grava-engine` and `grava-client`.
- [x] Root placeholder package/`src/main.rs` is removed.
- [x] Only approved dependencies are present.
- [x] Native client opens a window and exits on close.
- [x] Window resize and DPI changes update `WindowMetrics` and reach `GameState::on_resize`.
- [x] Simulation runs at fixed 60 Hz with interpolation alpha.
- [x] Catch-up is capped and excess time is discarded.
- [x] Suspend/resume resets timing.
- [x] Public API uses only engine-owned types; no winit types leak.
- [x] `Engine` is steppable; `run` is a convenience path.
- [x] No `unwrap` or `panic!` in engine code for recoverable failures.
- [x] `cargo fmt --all --check` passes.
- [x] `cargo clippy --workspace --all-targets -- -D warnings` passes.
- [x] `cargo test --workspace` passes.
- [x] `cargo check --workspace` passes.
- [x] `cargo check -p grava-engine -p grava-client --target wasm32-unknown-unknown` passes.
- [x] Module spec, roadmap, changelog, and README are updated.
- [x] ADRs 0001–0004 are consistent with the implementation.

## Review Gate

Implement on `feat/module-1-app-core`, run the checks, then stop and request review before staging or committing. Do not push or merge.

## Follow-Ups

- M2: render context, surface lifecycle, browser harness, `wasm-bindgen`.
- M3: deterministic ECS scheduling and per-tick input commands.
- M9: authority model, transport, prediction/reconciliation or lockstep.
