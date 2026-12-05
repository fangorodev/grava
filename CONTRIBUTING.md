# Contributing to Grava

**Status:** Accepted (2026-10-17)

Grava is developed module by module on short-lived branches. `main` must remain buildable and green.

## Branch Model

Never develop directly on `main`.

| Prefix | Use |
|---|---|
| `feat/<slug>` | New functionality or a roadmap module |
| `fix/<slug>` | Bug fixes |
| `docs/<slug>` | Documentation-only changes |
| `chore/<slug>` | Tooling, dependencies, repository maintenance |
| `refactor/<slug>` | Behavior-preserving restructuring |
| `test/<slug>` | Test-only changes |

Examples:

- `docs/bootstrap`
- `feat/module-1-app-core`
- `fix/wasm-clock-reset`
- `docs/module-3-spec`

One roadmap module per feature branch. Keep branches short-lived and rebase or merge `main` before requesting final review.

## Workflow

1. Read `AGENTS.md`, `VISION.md`, `ARCHITECTURE.md`, `ROADMAP.md`, the active module spec, and relevant ADRs.
2. Create a branch from `main` using the naming convention.
3. Implement only the active module's scope.
4. Run the Definition of Done checks.
5. Update the module spec, roadmap status, changelog, and any affected ADRs.
6. **Stop and request review before staging or committing.**
7. After explicit approval, make small conventional commits on the branch.
8. Do not push, merge, or open a PR unless explicitly asked.

This review-before-commit gate applies to agent-assisted and human changes alike.

## Commit Messages

Use Conventional Commits:

```text
feat(core): add fixed-timestep engine loop
fix(wasm): use web-time for frame clock
docs(adr): record scene format decision
chore(deps): add web-time for wasm targets
refactor(app): isolate winit adapter
test(frame): cover tick accumulator clamping
```

One logical change per commit. Do not mix formatting-only and behavior changes.

## Definition of Done

A module is done only when:

- All acceptance criteria in its module spec are met and checked off.
- `cargo fmt --all --check` passes.
- `cargo clippy --workspace --all-targets -- -D warnings` passes.
- `cargo test --workspace` passes.
- `cargo check --workspace` passes.
- The WASM check passes: `cargo check -p grava-engine -p grava-client --target wasm32-unknown-unknown`.
- The dummy client or example runs on the primary target when the module affects runtime behavior.
- Public API items are documented; no `unwrap` or `panic!` in engine code for recoverable failures.
- `ROADMAP.md`, the module spec, and `CHANGELOG.md` are updated.
- Any architectural decision has an ADR.
- No unapproved dependency was added.
- Platform-specific behavior and limitations are documented.

Some early modules may not have a workspace yet. In that case, run the equivalent checks for the crates that exist and state the limitation in the review summary.

## Module Lifecycle

1. Write or update `docs/modules/NN-<name>.md`.
2. Mark the module `Planned` in `ROADMAP.md`.
3. Start the branch and mark it `In progress`.
4. Implement, test, and update docs.
5. Review.
6. Commit after approval.
7. After merge, mark the module `Done` and add the changelog entry.

If scope changes during implementation, update the module spec first and ask for confirmation. Do not silently expand a module.

## Architectural Decisions

Use `docs/adr/NNNN-short-title.md` for decisions that affect:

- crate boundaries or dependency direction
- runtime/editor contracts
- timing, determinism, or multiplayer models
- serialization formats or platform strategy
- public API shape
- adding a dependency outside the allowed stack

ADR format:

```markdown
# NNNN. Title

- **Status:** Proposed | Accepted | Superseded | Rejected
- **Date:** YYYY-MM-DD
- **Supersedes:** none
- **Superseded by:** none

## Context

## Decision

## Consequences

## Alternatives Considered
```

ADRs are immutable once accepted. Supersede them with a new ADR instead of rewriting history.

## Dependencies

The allowed core stack is defined in `AGENTS.md`. New dependencies require:

1. User approval.
2. An ADR or an update to the dependency policy.
3. A note in the changelog.

Approved exceptions:

- `web-time` for WASM clocks.
- `wasm-bindgen` for the future browser harness.
- `serde`, `ron`, and `toml` for scene/project serialization, to be added when the asset module starts.

Do not use `Rc<RefCell<T>>` or `Arc<Mutex<T>>` to bypass ownership design.

## Documentation

- Keep `VISION.md` stable; change it deliberately.
- Keep `ARCHITECTURE.md` current when boundaries change.
- Update the module spec and roadmap for every module.
- Add or update an ADR for structural decisions.
- Update `CHANGELOG.md` for user-visible changes.
- Prefer Rustdoc on public API items.
- Do not create a separate task list that duplicates the roadmap.

## Terminology

Use the definitions in `docs/GLOSSARY.md`.

- Code term for an extension crate: **plugin**.
- Editor-facing composition term: **prefab** or **object**.
- Runtime ECS term: **entity**.
- Avoid using “module” for engine plugins in code; it collides with Rust modules.
