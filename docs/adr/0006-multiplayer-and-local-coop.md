# 0006. Multiplayer is core; authority model stays flexible

- **Status:** Accepted
- **Date:** 2026-10-17
- **Supersedes:** none
- **Superseded by:** 0009 (authority model only; other constraints stand)

## Context

The project owner has confirmed that multiplayer is a core requirement, covering both online real-time play and local co-op. The exact authority model (server-authoritative prediction, deterministic lockstep, or a hybrid) is not yet decided. Committing prematurely would over-constrain simulation, input, and serialization.

## Decision

- Treat both online and local multiplayer as first-class targets.
- Keep the simulation compatible with multiple authority models:
  - fixed 60 Hz simulation ticks
  - per-tick input commands
  - serializable state and input streams
  - deterministic-friendly iteration and system ordering
  - no transport or netcode types inside simulation code
- Local multiplayer uses multiple input sources and player identities from the input layer onward.
- Online transport, session management, matchmaking, prediction/reconciliation, and rollback are deferred to M9, but their architectural prerequisites start in M3.
- The authority model decision is deferred until M9, informed by genre and transport constraints.
- Do not promise anti-cheat. Trust boundaries must be documented when the authority model is chosen.

## Consequences

- The engine must pay the complexity cost of tick-indexed input and deterministic-friendly simulation early.
- Some conveniences that assume a single local player are disallowed in core APIs.
- Networking features cannot be bolted on without disturbing simulation design later.
- Transport and service choices remain open.
- Strict determinism may still require fixed-point math or tolerance-based reconciliation later; this is tracked as an open question.

## Alternatives Considered

- **Single-player first, add multiplayer later:** rejected because it would force rework of timing, input, and serialization.
- **Commit to lockstep now:** rejected because the genre mix and authority model are not settled.
- **Commit to server-authoritative rollback now:** rejected as premature; rollback is expensive and may not be needed for every game.
- **Local co-op only:** rejected; online multiplayer is in scope.
