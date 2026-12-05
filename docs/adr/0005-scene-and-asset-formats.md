# 0005. Scene and asset formats

- **Status:** Accepted
- **Date:** 2026-10-17
- **Supersedes:** none
- **Superseded by:** none

## Context

Scenes and prefabs must be editable by both humans and the future editor, and they must live in version control. `bincode` is compact and fast for runtime assets but produces opaque, non-diffable files and provides poor migration ergonomics for hand-edited content.

The current allowed stack lists `bincode`; human-readable scene formats require `serde` plus a text format.

## Decision

Use two layers:

- **Authoring formats:**
  - Scenes and prefabs: RON.
  - Project configuration: TOML.
- **Runtime distribution format:** `bincode` asset packs.

Additional consequences:

- Approve `serde`, `ron`, and `toml` as dependencies when M5 (Assets, Scenes, and Serialization) begins. They are not added in Module 1.
- The editor writes the same authoring formats the runtime reads. There is no editor-only scene format.
- Every scene and asset pack carries a schema version.
- Breaking format changes require migrations. Do not rely on best-effort deserialization for project data.
- The packed runtime format is for distribution and loading performance, not security. See ADR 0008.

## Consequences

- Scenes are diffable and mergeable in version control.
- The editor and hand-authored files share one format.
- The engine carries `serde`-based tooling in addition to `bincode`.
- Schema versioning and migration code become first-class maintenance obligations.
- Large binary assets should not be embedded in scene text; keep them as external assets and reference them by ID/path.

## Alternatives Considered

- **`bincode` for everything:** fastest to implement, but poor authoring and review experience.
- **Rust code as the only scene format:** code-first and type-safe, but hostile to visual editing and non-programmer content workflows.
- **JSON:** broadly supported but more verbose and less Rust-native than RON; TOML is preferable for configuration.
- **No packed format:** simpler pipeline, but worse load performance and larger distributions.
