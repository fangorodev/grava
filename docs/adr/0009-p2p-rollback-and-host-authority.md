# 0009. P2P-first multiplayer: rollback combat tier and host-authoritative environment tier

- **Status:** Accepted
- **Date:** 2026-12-05
- **Supersedes:** the authority-model deferral in ADR 0003 and ADR 0006 (their other decisions stand)
- **Superseded by:** none

## Context

Grava's target games are a horde-survival PvE experience, platform-fighter PvP (1v1 and 2v2 first, up to 8), and objective PvPvE modes such as capture-the-nexus. There is no dedicated-server budget at launch, so sessions are peer-to-peer with one player acting as a trusted host.

ADR 0006 kept the authority model flexible and deferred the decision to M9. This ADR resolves that direction without invalidating ADR 0006's other constraints (multiplayer is core, local co-op is first-class, no transport types in simulation).

Rollback netcode exchanges only per-tick input commands and is natively peer-to-peer. Host-authoritative simulation is the same trust model as a server, hosted by a player. The genre therefore needs both, composed per mode, rather than a single global choice.

## Decision

- Sessions are P2P-first. The engine core has no dedicated-server dependency. A dedicated server, if added later, is an additional host implementation of the same simulation, not a different netcode model.
- Each session has one trusted host peer. Trust is explicit: there is no anti-cheat guarantee (see ADR 0006 and ADR 0008).
- Two composable network tiers:
  - **Combat tier** — deterministic rollback. All peers simulate all players; only per-tick input commands cross the network over a full mesh. Covers player movement, hitboxes, projectiles, timers, and ability state.
  - **Environment tier** — host-authoritative. The trusted host simulates enemy AI, waves, and NPC state; clients receive spawn events and authoritative transforms while predicting their own player.
- **Cosmetic tier** — particles, decorative sprites, and similar effects are simulated locally, never synchronized, and never part of rollback state.
- Mode mapping:
  - Platform-fighter PvP: combat tier only.
  - Horde co-op: combat tier for players plus environment tier on the host.
  - Capture-the-nexus: combat and environment tiers.
- The input layer supports rollback and input-delay lockstep per session over the same fixed tick and command stream. Rollback is the default for combat modes.
- Connectivity uses a minimal signaling/relay service for matchmaking and NAT traversal. The relay never simulates; simulation remains fully P2P. A zero-server path (manual address or LAN) remains possible.
- Transport is swappable and never appears in simulation types.
- Launch scope is 1v1 and 2v2 PvP. Sessions up to 8 are validated later through network testing. The worst link must not degrade a session indefinitely: cap the rollback window and apply connection-quality penalties.
- Replays and desync detection build on the tick-indexed input command stream.

## Consequences

- Multiplayer can ship without server infrastructure.
- Rollback compute for the combat tier is small; the hard problems are NAT traversal and worst-link quality, not simulation cost.
- Environment-tier bandwidth stays bounded because cosmetic effects never leave the machine.
- Trusted-host cheating and client input tampering are accepted and documented. Server-authoritative validation remains possible if a dedicated server is added later.
- The engine must maintain a deterministic combat tier and deterministic-friendly rules from M3 onward (see ADR 0010).
- Adding dedicated servers later is a hosting change, not a simulation rewrite.

## Alternatives Considered

- **Server-authoritative only:** strongest cheat resistance, but requires infrastructure that is not available at launch. Kept as a future hosting option.
- **Pure lockstep everywhere:** simple, but laggy and stalls on the slowest peer; unsuitable for fast platform fighters. Kept as a per-session fallback over the same input layer.
- **Rollback for the whole world, including tens of thousands of particles:** infeasible and pointless. Rejected through the tier boundary.
- **Deterministic P2P simulation of PvE enemies:** forces every peer to simulate all AI deterministically, multiplying cost and inviting desync. Host authority is cheaper and simpler.
