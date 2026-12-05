# 0008. Console is aspirational; packing is not DRM

- **Status:** Accepted
- **Date:** 2026-10-17
- **Supersedes:** none
- **Superseded by:** none

## Context

The platform priority list places console last. Console development requires proprietary SDKs, NDAs, certification, platform-specific input, and likely renderer backend work. None of that is available or appropriate in the current phase.

The vision also mentions encrypting game files or applying “whatever privacy measure modern engines take,” with the caveat that encryption may be skipped if it harms performance.

## Decision

- Console support is an aspirational post-M10 assessment, not a delivery promise.
- Do not design speculative console abstractions or public APIs around unavailable backends.
- Keep renderer, input, and platform boundaries clean enough that console backends could be added later, but do not pay for them now.
- Runtime assets are distributed as `bincode` packs.
- Optional obfuscation may be added later as a best-effort deterrent.
- Do not implement runtime asset decryption, DRM, anti-tamper, or anti-cheat as core engine features.
- Document clearly that packing and obfuscation are not security mechanisms.

## Consequences

- The engine stays focused on PC, mobile, and web.
- Asset protection claims remain honest and do not impose runtime decryption costs.
- Console work, if it happens, will require a dedicated backend and partnership effort.
- Games with strong anti-cheat or content-protection needs must solve those at the game/service level.

## Alternatives Considered

- **Plan console architecture now:** wastes effort on unknown SDK constraints and may distort public APIs.
- **Encrypt assets at runtime:** adds CPU cost, key management problems, and false security; rejected.
- **No packing at all:** simpler, but worse distribution performance and larger asset bundles. Packing remains useful independently of protection.
