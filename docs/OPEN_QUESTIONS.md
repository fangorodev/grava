# Open Questions

**Status:** Living document (2026-10-17)

These are unresolved decisions. Each entry records why it matters, a recommendation, and the milestone by which it should be resolved. When a decision is made, create or update an ADR and remove or mark the entry here.

## Resolved Decisions

These are settled and should not be reopened casually:

- **Simulation rate:** fixed 60 Hz simulation with render interpolation. See ADR 0003.
- **Multiplayer scope:** online real-time and local co-op are both in scope; the authority model remains flexible. See ADR 0006.
- **Scene format:** RON scenes/prefabs, TOML project configuration, `bincode` asset packs. See ADR 0005.
- **Editor UI:** egui is editor-only; runtime UI is separate. See ADR 0007.
- **Console and asset protection:** console is aspirational; packing/obfuscation is not DRM. See ADR 0008.
- **WASM clock:** `web-time` is required for browser timing. See ADR 0004.
- **Extension model:** compile-time plugins; no runtime dynamic library loading. See ADR 0001.

## Networking and Determinism

### Multiplayer authority model

- **Why:** Server-authoritative prediction, deterministic lockstep, and hybrid models impose different requirements on simulation, input, and state serialization.
- **Recommendation:** Keep the simulation deterministic-friendly and input-command-based now. Decide by M9. For a dense action game, server-authoritative simulation with client prediction and reconciliation is the most likely default; add rollback only if the genre requires it.
- **Needed by:** M9 (architecture must remain compatible from M3 onward).

### Cross-platform determinism strategy

- **Why:** Floating-point math can differ across CPUs, compilers, optimization levels, and WebAssembly. Lockstep and strict replays require identical results.
- **Recommendation:** Start with deterministic-friendly rules (fixed tick, ordered iteration, seeded RNG, no wall-clock in simulation) and tolerance-based reconciliation. If strict lockstep becomes a requirement, evaluate fixed-point math for simulation-critical values.
- **Needed by:** M3 (rules), M9 (netcode model).

### Network transport

- **Why:** Native and WASM need compatible transports. UDP is available natively but not directly in browsers; WebTransport/WebRTC introduce browser constraints.
- **Recommendation:** Keep transport behind an abstraction. Evaluate a UDP-based native transport plus WebTransport/WebRTC for web. Do not let transport types leak into simulation code.
- **Needed by:** M9.

### Online services

- **Why:** Matchmaking, relay servers, NAT traversal, accounts, and telemetry are significant scope.
- **Recommendation:** Treat matchmaking/accounts as game- or service-level concerns, not engine core. Provide transport and session primitives; leave service integration to the game.
- **Needed by:** M9.

### Replays and save/load

- **Why:** Replays require initial state plus tick-indexed input commands; save/load requires versioned scene and world serialization.
- **Recommendation:** Design the input command stream and scene format to support replays. Add save/load in M5, replay support alongside M9.
- **Needed by:** M5 and M9.

### Anti-cheat and security

- **Why:** Server authority and client prediction affect trust boundaries.
- **Recommendation:** Do not promise anti-cheat. Document trust boundaries and make server-authoritative validation possible. Anti-cheat is a game/service responsibility.
- **Needed by:** M9.

## Simulation and Runtime

### Runtime UI implementation details

- **Why:** The approach is settled (a lightweight ECS-driven retained UI, separate from egui), but layout, text shaping, input focus, and rendering integration are not.
- **Recommendation:** Keep the UI data-oriented and separate from editor code. Start with bitmap/pixel fonts. Defer rich text shaping and localization to a later milestone.
- **Needed by:** M7.

### Scaling and pixel-perfect policy

- **Why:** Pixel-art games need crisp sampling and predictable integer scaling, but window sizes vary across PC, mobile, and web.
- **Recommendation:** Use a logical resolution in the 960x540–1280x720 range, integer scaling when possible, and letterboxing otherwise. Make the policy configurable per game.
- **Needed by:** M2.

### Web and mobile performance budgets

- **Why:** The current budgets are desktop-oriented; browser and mobile limits differ substantially.
- **Recommendation:** Set separate budgets after the M2 renderer benchmarks. Start with 25% of desktop entity counts on web/mobile until measured.
- **Needed by:** M2/M3.

### Runtime scripting

- **Why:** The vision is code-first, but AI behavior and abilities may benefit from data-driven or scripted definitions.
- **Recommendation:** Do not add a runtime scripting language. Prefer Rust plugins plus data-driven formulas/parameters. Revisit only if authoring friction becomes a proven problem.
- **Needed by:** Not scheduled.

### Hot reload

- **Why:** Fast iteration on scenes and assets is valuable; hot-reloading Rust code is platform-specific and complex.
- **Recommendation:** Plan hot reload for assets/scenes, not Rust code. Defer until the editor and asset pipeline exist.
- **Needed by:** M8.

## Content, Assets, and Editor

### Scene schema versioning

- **Why:** RON scenes will evolve; old projects must not silently break.
- **Recommendation:** Put a schema version in every scene and asset pack. Write migrations before breaking changes. Do not rely on best-effort deserialization.
- **Needed by:** M5.

### Scene merge conflicts

- **Why:** Human-readable scenes are diffable but concurrent editing can still conflict.
- **Recommendation:** Keep scene files granular (scenes/prefabs separated) and avoid embedding large binary blobs. Do not attempt a custom merge tool until real conflicts appear.
- **Needed by:** M5.

### Text, fonts, and localization

- **Why:** Runtime UI, debugging, and game content need a text pipeline.
- **Recommendation:** Start with bitmap/pixel fonts for the pixel-art use case, then add broader font support if needed. Localization is a later game-level concern.
- **Needed by:** M7.

### Editor debug protocol

- **Why:** The editor must run the game and inspect entities, systems, and performance without coupling internals.
- **Recommendation:** Expose a read-only inspection API from the runtime and use engine-owned snapshot types. Do not let egui types enter the runtime.
- **Needed by:** M8.

### Audio

- **Why:** Audio is missing from the current stack and is required for most games.
- **Recommendation:** Choose a crate when M7 starts; evaluate `kira` for game-oriented mixing and `rodio` for simplicity. Keep audio behind an engine-owned interface. Do not choose now.
- **Needed by:** M7.

### Gamepad

- **Why:** The input scope lists keyboard, mouse, and touch; gamepad is important for PC and console-adjacent targets.
- **Recommendation:** Design the input action layer device-agnostic in M4 and add gamepad support immediately after, or in M4 if the crate choice is straightforward. Do not bake keyboard-specific actions into simulation code.
- **Needed by:** M4.

### Console feasibility

- **Why:** Console targets require proprietary SDKs, NDAs, certification, and platform-specific renderer/input backends.
- **Recommendation:** Treat console as a post-M10 feasibility assessment. Do not reserve speculative console abstractions; keep backend boundaries clean enough to add them later.
- **Needed by:** M10.

### Asset protection

- **Why:** Packing and obfuscation are often conflated with security.
- **Recommendation:** Ship `bincode` packs with an optional obfuscation pass. Document that this is not encryption or DRM. Revisit only if a concrete threat model appears.
- **Needed by:** M10.

## Project and Process

### Licensing

- **Why:** The repository needs a license before external contributions or distribution.
- **Recommendation:** Use dual MIT/Apache-2.0, the Rust ecosystem default. Decide before the first public release; add `LICENSE-MIT` and `LICENSE-APACHE`.
- **Needed by:** Before public distribution.

### Plugin API versioning

- **Why:** Plugins are compile-time crates; breaking engine APIs will break them.
- **Recommendation:** Keep the public API small and version the engine pre-1.0 with documented breaking changes. Do not promise plugin ABI stability before 1.0.
- **Needed by:** M3 onward.

### CI and remote hosting

- **Why:** The Definition of Done assumes automated checks; the repository currently has no remote.
- **Recommendation:** Add a CI workflow for fmt, clippy, test, check, and WASM check when a remote is created. Until then, run the commands locally and record results in the review summary.
- **Needed by:** Before the first remote push.

### WASM target availability

- **Why:** The current development toolchain is Homebrew Rust without rustup; the WASM target may not be installed.
- **Recommendation:** Install a rustup-managed toolchain for cross-target checks, or configure the current toolchain's target support. CI should use rustup with `wasm32-unknown-unknown`.
- **Needed by:** M1.

### Browser harness

- **Why:** M1 is compile-check-only for Web; actual browser execution needs `wasm-bindgen`, an HTML/canvas host, and packaging.
- **Recommendation:** Add the browser harness in M2 when the renderer can produce visible output. Do not add `wasm-bindgen` in M1.
- **Needed by:** M2.
