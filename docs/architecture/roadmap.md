# AudiaCore roadmap

Stages 0–9 are closed as foundation/proof milestones. Each later slice must prove the smallest real requirement, run the relevant validation matrix, then reassess every new abstraction before continuing. A planned abstraction is not automatically retained.

## 9. Application assembly — ACCEPTED PROOF

Stage 9 proved application-owned typed composition with external source acquisition kept outside normal runtime semantics.

Accepted boundary:

```text
Cargo/package metadata
        -> source resolution
        -> concrete typed implementations
        -> explicit application/bootstrap construction
        -> Application<C>
        -> normal source-agnostic runtime
```

Accepted outcomes:

- local path and exact-revision Git implementations can satisfy the same AudiaCore contract with identical application source;
- locked source-equivalence proof passed Ubuntu 24.04, macOS 15, and Windows 2025;
- a temporary external Rust proof consumer composed Managed Content/native host state and an event stream through an application-owned composition struct;
- that proof consumer passed rustfmt, Clippy, tests, and execution on all three platforms;
- `Application<C>` remains the core composition seam and gained only `composition_mut()` for explicitly mutating caller-owned composition state;
- no custom source resolver, plugin framework, runtime registry, service locator, dependency container, generic composition crate, or universal `Component` trait was justified.

The external consumer lived on the legacy AUDiaGentic line only to prove the boundary. Its integration PR was closed unmerged once the greenfield ownership boundary was clarified. It is not a production destination for the Rust rebuild.

Package install/update/remove, component compatibility metadata, declarative assembly above Cargo, and dynamic loading (including a WASM plugin runtime) remain separate deferred concerns that require their own concrete consumer. Compile-target portability is qualification of existing capabilities, not runtime loading.

Proof progression, commits, workflow runs, and lock classification are preserved in `stage9-application-assembly.md`.

## Core capability boundary — CURRENT

AudiaCore is the reusable application platform, not a minimal kernel. Configuration, error handling/message catalogues, diagnostics, host access, reconciliation, Managed Content, messaging, workflow, time, and other broadly reusable application facilities remain core-repository concerns when expressed without protocol/vendor coupling.

ACP, MCP, A2A, MQTT transport, provider implementations, and similar integrations are separate repositories that depend on AudiaCore and are composed externally through Cargo.

AudiaCore must standardize one canonical messaging/event model. A future queue capability must evolve the current event semantics rather than introduce a second incompatible engine. See `core-capabilities.md`.

## Foundation qualification — before production bootstrap

For each admitted contract, demonstrate successful behavior, invalid input and
failure handling, authority/ownership boundaries, and relevant platform-specific
edge cases. Assert effects directly (including no-op and conflict paths), not
just final state. Use Cargo's dependency metadata, public API tests, private
boundary tests and compile-fail examples; source-text checks are supplementary
review guards, not proof of semantics. Retain the smallest implementation,
remove unearned constructs, and record valid deferred or external requirements
rather than maintaining speculative APIs.

Remaining qualification work, before expanding the foundation:

1. Close the current contract gaps: bind Managed Content plans to the intended
   resource and authority scope (without claiming physical file identity or
   atomic conditional mutation); validate the existing narrow dotted-path
   template grammar; document that exact-input configuration fingerprints may
   disclose information about low-entropy secrets and must not be published as
   safe metadata. Keep credential resolution for bootstrap.
2. Qualify existing crates for native and `wasm32-unknown-unknown` compilation
   wherever their semantics permit. Record the actual target support and
   isolate native-only dependencies. Compile success is not behavioral
   equivalence; qualify browser execution when a concrete browser consumer
   needs it. No WASM runtime, browser framework or new abstraction is implied.
3. Clarify native and relative path interpretation, symlink handling,
   containment, and the scope of existing read/write authority before adding
   filesystem operations. Review existing atomicity and durability guarantees
   without exposing internal mechanisms.

Keep this pass limited to existing contracts and qualification. Use the
[reuse-first dependency policy](dependencies.md#reuse-first-admission);
do not add speculative APIs, frameworks or new crates.

## Next implementation checkpoint — greenfield application/bootstrap

Build the first production application/bootstrap surface **inside this AudiaCore repository**, above the accepted foundation.

Acceptance:
- application-owned typed composition;
- explicit construction/injection into `Application<C>`;
- source selection remains Cargo/build metadata;
- no reuse of legacy AUDiaGentic application code as an implementation base;
- no service locator, dependency container, runtime registry, generic manager, or universal `Component` trait;
- re-evaluate whether any reusable application crate is actually earned only after the concrete implementation exists.

Credential references and resolution are deferred bootstrap requirements:
earn the reference format and resolution seam from actual application sources
and credential consumers. Evaluate established secret-storage libraries when
owned credentials require memory hygiene. Neither a generic secret-key type
nor a resolver is required by the existing sensitive-value wrapper.

Text sanitization, arbitrary-output scanning, secret detection/classification,
DLP, and credential vault implementations are external security capabilities,
not obligations of the foundation. Reconsider them only for a concrete
consumer; do not reintroduce dormant text-redaction helpers.

### Consumer-driven host extensions — candidates, not committed APIs

Use production bootstrap or an independent consuming application to demonstrate
each missing primitive. A separate planning application owns its planning,
repository, collection and persistence semantics; it is not part of AudiaCore.

- First candidates: scoped directory enumeration and metadata inspection,
  directory creation and empty-directory removal. Extend existing host
  ownership only where necessary; do not require unrelated implementations
  to implement operations they do not use. Establish discovery authority
  explicitly; do not silently broaden existing grants.
- Use Rust `Path`/`PathBuf` and existing capability-relative APIs. Add logical
  path semantics only if native paths cannot satisfy a real portable consumer.
  Compose recursion from enumeration; defer recursive deletion until justified.
- Retain existing native atomic replacement, staging, synchronization and
  permission behavior. Add exclusive creation or other individual operations
  only for a demonstrated requirement.
- Qualify advisory coordination using standard Rust file locking or maintained
  libraries before adding any shared contract. Advisory locks coordinate
  cooperating participants only. Defer conditional replace/remove until the
  required guarantee can be proved; observation followed by mutation is not
  atomic compare-and-swap.

Do not introduce universal resource/provider abstractions, transaction engines,
repository management, distributed coordination or application policies.
Application-specific and independently reusable higher-level capabilities
can remain outside AudiaCore.

## 10. Managed Content higher slices

Use real content-management requirements to add only earned structured/partial ownership, preservation, prune/restore, verification, compensation, and evidence semantics.

## 11. Probe / observation

Introduce a sibling observation capability only for a real reusable observation need. No probe registry/provider framework.

## 12. Software lifecycle and managed package lifecycle

Add install/upgrade/uninstall/version semantics only when a real integration or application needs the platform to manage software/component packages. Keep package-manager mechanics out of host contracts and separate from application composition.

## 13. Durable execution

Compose workflow/events/time into application-level durability only as required by a real use case. Persistence, retries, compensation, status, diagnostics, and artifacts are earned independently.

## 14. Provider / ACP ecosystem — EXTERNAL MODULES

Build ACP and provider integrations in separate repositories against AudiaCore. If multiple external modules demonstrate a genuinely protocol-neutral provider/session contract that applications need to share, admit only that smallest contract into AudiaCore. Provider implementations, ACP negotiation, transport, and source discovery remain outside the core repository.

## 15. Interoperability surfaces — EXTERNAL MODULES

Build MCP, A2A, ASA, protocol control channels, and other integration surfaces as separately maintained repositories against the canonical AudiaCore application/execution/messaging model. They must not create parallel task, authority, workflow, messaging, status, or persistence models.
