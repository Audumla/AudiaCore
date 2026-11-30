# AudiaCore build rules

Canonical records:

- `docs/architecture/layer-lock.md` — current ownership/dependency rules;
- `docs/architecture/target-state.md` — required and deferred capabilities;
- `docs/architecture/roadmap.md` — proof sequence;
- `docs/architecture/revalidation.md` — historical acceptance evidence;
- `docs/architecture/dependencies.md` — dependency admission.

## Rules

- Build upward from proven contracts. New abstractions require a concrete consumer.
- After every accepted slice, reassess new constructs and keep only what remains necessary and correctly owned.
- Dependencies and vocabulary point downward. Lower layers do not acquire application/provider/plugin semantics.
- Sources provide data; resolution produces validated settings; application policy expresses intent; capabilities receive narrow requests.
- Policy never grants effect authority. Explicit authorities cross host contracts; native adapters perform effects.
- `audiacore-core` remains capability-neutral and effect-free. `Application<C>` is only an opaque composition seam, not a container framework.
- Reconciliation owns desired-versus-observed planning only.
- Managed Content is the canonical capability family. Its current implementation is only the whole-file slice; higher ownership semantics must be earned explicitly.
- Stable error-code prefixes own error category. Component `errors.yaml` files contain only canonical message and resolution.
- Keep domain events, operation evidence, tracing, execution output, status, and diagnostics distinct.
- External source resolution happens before application/bootstrap assembly. Normal runtime receives typed collaborators and does not know whether implementations were built in, local, or externally sourced.
- Package lifecycle and runtime loading are separate higher concerns; do not fold them into composition by default.
- First-party and external implementations must use the same typed capability/component seam after resolution.
- Do not add service locators, generic managers, global registries, ambient context, universal component lifecycle traits, or plugin frameworks without concrete multi-consumer evidence.
- Prefer standard-library and already-admitted APIs; compare maintained alternatives before adding custom infrastructure. Minimize total maintenance, not dependency count. Record why a new implementation or dependency is necessary.
- Direct third-party dependencies are admitted once at the workspace root and must be maintained, proportionate, platform-compatible, and correctly layered.
- Follow Cargo's standard layout and Rust API Guidelines: split modules by responsibility, keep stable public re-exports, use package-local tests/ for public API contracts, tests/common/mod.rs for shared integration fixtures, and cfg(test) child modules for private implementation tests. Keep small cohesive unit tests inline; move substantial suites to separate files. Do not add layers or crates merely to shorten files.
- Git history is the archive. Remove obsolete proving code, compatibility aliases, old terminology, generated artifacts, and duplicate instructions from the active tree.

Every production change must pass formatting, Clippy, tests, dependency admission, semantic layer gates, supply-chain checks, and Ubuntu/macOS/Windows CI.
