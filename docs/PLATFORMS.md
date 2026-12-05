# Platform Strategy

**Status:** Accepted (2026-10-17)

Grava targets platforms in this order:

1. PC (Windows, macOS, Linux)
2. Mobile (iOS, Android)
3. Web (`wasm32-unknown-unknown`)
4. Console (aspirational)

The order reflects validation and development priority, not importance to players. PC is where correctness, tooling, and performance are established first. Mobile and web must remain buildable in design from the start.

## PC

- Primary development and validation target.
- Winit windowing and wgpu rendering on Vulkan, Metal, and DirectX 12 backends.
- Window resize, DPI scale factor changes, and fullscreen are expected from Module 1 onward.
- File system access is available.
- Threading is available, but the simulation remains single-authority and tick-driven.
- Packaging and installer tooling are deferred to M10.

## Mobile

- iOS and Android use winit's platform support and wgpu surface handling.
- Applications must tolerate repeated `resumed`/`suspended` events; render surfaces may be invalidated while suspended.
- Touch is a first-class input source.
- Battery, thermal throttling, and memory pressure matter; performance budgets for mobile are set after the renderer exists.
- Text input, IME, safe areas, and screen orientation are later UI/platform work.
- Building requires platform toolchains (Xcode, Android NDK) and is not part of early CI until the renderer exists.

## Web

- Target: `wasm32-unknown-unknown`.
- Winit uses `EventLoopExtWebSys::spawn_app`; `run_app` is not available when the target supports exception handling.
- Module 1 requires only a WASM compile check. A runnable browser harness is deferred to M2, when rendering can produce visible output.
- `std::time::Instant` panics on `wasm32-unknown-unknown`; the engine uses `web-time`.
- `wasm-bindgen` is required for the browser entrypoint. It is approved but not used in Module 1.
- Assume single-threaded execution by default. `SharedArrayBuffer`, threads, and some networking features require special browser headers and permissions; do not depend on them in core systems.
- No direct filesystem. Assets must be fetched, embedded, or streamed through the asset layer.
- Rendering will use whichever wgpu backend is available in the browser (WebGPU where supported, WebGL2 fallback where practical). The exact support matrix is an M2 decision.
- Audio requires user interaction before playback; defer to M7.
- Browser tab suspension and page lifecycle map to `suspended`/`resumed`; simulation pauses and the clock resets.

## Console

- Not supported in the near term.
- Requires vendor SDKs, NDAs, certification, platform-specific input, and likely renderer backend work.
- Do not design public APIs around unavailable console backends.
- Console feasibility is an M10 assessment, not a delivery promise.

## Distribution and Asset Protection

- Assets are packed with `bincode` for runtime distribution.
- Optional obfuscation may be added later.
- No runtime decryption, DRM, or security guarantee is promised.
- Game-specific packaging, installers, and store integrations are M10 or game-level concerns.

## Build and Check Matrix

The minimum checks by stage:

| Stage | Native | WASM | Mobile |
|---|---|---|---|
| M1 | run + test + clippy | `cargo check` | not yet |
| M2 | run + test + clippy | runnable browser harness | build check when toolchains exist |
| M3+ | run + test + clippy | run + test where possible | build check + lifecycle test |

Exact commands live in `AGENTS.md` and `CONTRIBUTING.md`.

## Development Environment Note

The current machine uses a Homebrew Rust toolchain without rustup. The `wasm32-unknown-unknown` target may not be installed. For cross-target checks, use a rustup-managed toolchain:

```bash
rustup target add wasm32-unknown-unknown
```

CI should use a rustup toolchain and include the WASM target from the first workflow.
