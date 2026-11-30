# AudiaCore build rules

Canonical records:

- `docs/architecture/layer-lock.md` — current ownership/dependency rules;
- `docs/architecture/target-state.md` — required and deferred capabilities;
- `docs/architecture/roadmap.md` — proof sequence;
- `docs/architecture/revalidation.md` — historical acceptance evidence;
- `docs/architecture/dependencies.md` — dependency admission;
- `docs/architecture/coding-standard.md` — Rust naming, module layout, test isolation and build conventions.

## Rules

- Build upward from proven contracts. New abstractions require a concrete consumer.
- After every accepted slice, reassess new constructs and keep only what remains necessary and correctly owned.
- Dependencies and vocabulary point downward. Lower layers do not acquire application/provider/plugin semantics.
- Sources provide data; resolution produces validated settings; application policy expresses intent; capabilities receive narrow requests.
- Policy never grants effect authority. Explicit authorities cross host contracts; native adapters perform effects.
- `audiacore-core` remains capability-neutral and effect-free. `Application<C>` is only an opaque composition seam, not a container framework.
- Reconciliation owns desired-versus-observed planning only.
- Managed Content is the canonical capability family. Its current implementation is only the whole-file slice; higher ownership semantics must be earned explicitly.
- Stable error-code prefixes own error category. Owner-local `resources/errors.yaml` files contain only canonical message and resolution.
- Keep domain events, operation evidence, tracing, execution output, status, and diagnostics distinct.
- External source resolution happens before application/bootstrap assembly. Normal runtime receives typed collaborators and does not know whether implementations were built in, local, or externally sourced.
- Package lifecycle and runtime loading are separate higher concerns; do not fold them into composition by default.
- First-party and external implementations must use the same typed capability/component seam after resolution.
- Do not add service locators, generic managers, global registries, ambient context, universal component lifecycle traits, or plugin frameworks without concrete multi-consumer evidence.
- Reuse standard-library and maintained library implementations before writing custom code. Compose existing capabilities first; extend the existing owner only for a demonstrated gap. Follow the dependency policy; do not add wrappers, public APIs or new layers merely for reuse or portability.
- Direct third-party dependencies are admitted once at the workspace root and must be maintained, proportionate, platform-compatible, and correctly layered.
- Follow the [Rust coding standard](docs/architecture/coding-standard.md), including separate test implementations and owner-local error definitions.
- Git history is the archive. Remove obsolete proving code, compatibility aliases, old terminology, generated artifacts, and duplicate instructions from the active tree.

Every production change must pass formatting, Clippy, tests, dependency admission, semantic layer gates, supply-chain checks, and Ubuntu/macOS/Windows CI.
