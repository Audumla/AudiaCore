# AudiaCore dependency decisions

Status: **ACCEPTED FOUNDATION POLICY**.

## Admission

A direct dependency is admitted only when a concrete consumer requires it and maintenance/stewardship, security/provenance, license, MSRV/platform support, transitive cost, and layer placement are acceptable.

Controls:
- root `[workspace.dependencies]` is the direct third-party approval point;
- members inherit approved dependencies with `workspace = true`;
- local path dependencies in this workspace must resolve to workspace members;
- `Cargo.lock` is committed and normal CI uses `--locked`;
- `scripts/check-dependency-admission.py` covers direct dependency tables;
- `deny.toml` plus SHA-pinned `cargo-deny` gates advisories, licenses, and sources;
- accepted GitHub Actions use immutable SHAs.

## Current direct dependencies

| Dependency | Role | Boundary |
| --- | --- | --- |
| `cap-std 4.0.3` | capability-relative filesystem implementation | `audiacore-host-native` only |
| `serde 1.0.229` | typed deserialization | data boundaries only |
| `serde_json 1.0.154` | explicit mapping values for templates | `audiacore-template` |
| `toml 1.2.3` | parse already-acquired config content | `audiacore-config` |
| `yaml_serde 0.10.7` | strict caller-supplied error catalogue parsing | `audiacore-error-catalog` |
| `tracing 0.1` | structured spans and events | `audiacore-logging`, application-edge smoke test |
| `tracing-subscriber 0.3` | optional standard formatted logging subscriber and filtering | `audiacore-logging` |

No dependency is retained solely because an historical proof used it.

## Toolchain and maintenance

The build and revalidation toolchain is pinned to Rust 1.100.1; the workspace retains Rust 1.95 as its minimum supported version, with a separate locked Ubuntu compile gate. The November 2026 maintenance review advances serde_json and toml within their existing major versions and updates the immutable cargo-deny action pin to v2.1.5 (cargo-deny 0.22.2). Other direct dependencies retain their existing requirements; exact resolved versions remain in Cargo.lock.

## Stage 9 source policy

The AudiaCore foundation workspace remains free of Git dependencies.

Stage 9 proved external sourcing from a **standalone application outside this workspace** using both:

- a local path dependency;
- a Git dependency pinned to an exact revision.

The same application source and AudiaCore contract worked with both source forms, with committed lockfiles and successful Ubuntu/macOS/Windows validation. A temporary external proof consumer in the legacy AUDiaGentic repository also consumed AudiaCore from an exact-revision Git source and passed its locked three-platform build/test/run matrix. That consumer was proof evidence only and was not an accepted production integration target.

Therefore:

- external application/component Git sources are an application/build concern, not an AudiaCore workspace dependency class;
- exact revisions plus committed application lockfiles are the accepted mechanism for the proved Git-source case;
- the proof does not relax foundation dependency admission;
- AudiaCore does not need a custom source resolver or registry for this requirement.

Reopen this policy only if a later AudiaCore production consumer itself requires a new dependency/source class, or a concrete application requirement cannot be expressed safely through standard Cargo/package mechanisms. Detailed evidence is in `stage9-application-assembly.md`.

## Deferred candidates

- `config-rs`: reconsider when a real application needs file/environment/other config source acquisition. Source acquisition stays outside `audiacore-config`.
- `toml_edit` or another maintained structured editor: reconsider when a concrete Managed Content slice requires format-preserving mutation.
- OpenTelemetry/remote exporters: consider only once a real application needs cross-process telemetry; `tracing` and `tracing-subscriber` are already readmitted in the maintained `audiacore-logging` application-edge crate.
- dynamic loading/WASM/IPC libraries: select only after runtime extension deployment/isolation requirements are concrete.

Reopen this record whenever a direct dependency/action is added, removed, materially upgraded, or becomes stale/vulnerable, or when a target capability reaches implementation and needs ecosystem support.
