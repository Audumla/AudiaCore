# AudiaCore dependency decisions

Status: **ACCEPTED FOUNDATION POLICY**.

## Admission

A direct dependency is admitted only when a concrete consumer requires it and maintenance/stewardship, security/provenance, license, MSRV/platform support, transitive cost, and layer placement are acceptable.

Controls:
- root `[workspace.dependencies]` is the direct third-party approval point;
- members inherit approved dependencies with `workspace = true`;
- local path dependencies in this workspace must resolve to workspace members;
- `Cargo.lock` is committed and normal CI uses `--locked`;
- `scripts/check-dependency-admission.py` covers parsed direct dependency tables and Cargo metadata for exact layer edges, dependency kinds and target conditions;
- `deny.toml` plus SHA-pinned `cargo-deny` gates advisories, licenses, and sources;
- accepted GitHub Actions use immutable SHAs.

## Reuse-first admission

Prefer existing standard-library functionality, admitted crates, and suitable maintained
libraries over custom implementations. Compare them against the concrete requirement
and select the simplest sufficient option; minimize total maintenance, not dependency
count. Use library APIs directly wherever possible. Add an AudiaCore contract only
where shared semantics, authority or interchangeable implementations require one.
Keep underlying implementation mechanisms private; do not wrap an API just to rename
it or maintain parallel implementations. Record why custom code is necessary when
no suitable library meets the capability, security and platform guarantees. Follow
the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).

### Foundation hardening decision (November 2026)

- Keep [cap-std](https://docs.rs/cap-std/4.0.3/cap_std/) for directory-relative I/O:
  creation mode and handle-based permission setting are already supported.
  [cap-tempfile](https://docs.rs/cap-tempfile/4.0.3/cap_tempfile/struct.TempFile.html)
  defaults to ordinary file creation permissions, not private named staging files;
  [cap-std-ext](https://docs.rs/cap-std-ext/latest/cap_std_ext/dirext/trait.CapStdExtDirExt.html)
  has atomic replacement but does not solve full metadata/ACL preservation.
  Retain the small existing create-new/rename/sync routine for this cross-platform
  slice rather than introduce another dependency without a secure-creation proof.
- Reuse [Child::wait](https://doc.rust-lang.org/std/process/struct.Child.html#method.wait)
  by leaving untransferred pipes with Child. Tokio process support is a candidate
  when a real asynchronous execution consumer exists.
- Keep Sensitive<T> as an explicit redaction marker, not a zeroizing secret store.
  [secrecy](https://docs.rs/secrecy/latest/secrecy/) is a candidate for owned credential
  storage; it does not redact intermediate TOML or arbitrary parser diagnostics.
- Keep explicit typed config resolution for now. Compare
  [Figment](https://docs.rs/figment/latest/figment/) and config-rs against the actual
  bootstrap acquisition, provenance, precedence and secret requirements before
  implementing additional source/merge infrastructure.
- Use Rust ownership for the event sequence allocator; borrow conditional-write
  semantics from [HTTP If-Match](https://www.rfc-editor.org/rfc/rfc9110.html#name-if-match)
  without assuming that a separate filesystem read/write is atomic.
- Retain tracing and emit correlation identity directly on coded failure events;
  filtered spans do not supply required event fields.

No third-party dependency or architectural layer is added by these changes.

### Foundation qualification decision

Admit [cap-fs-ext 4.0.3](https://docs.rs/cap-fs-ext/4.0.3/cap_fs_ext/trait.OpenOptionsSyncExt.html)
only in the Unix native host adapter. Its nonblocking open option preserves
capability-relative opening and avoids a FIFO open blocking after a target
changes type between metadata inspection and opening. This is the maintained
extension of the already-admitted cap-std stack: same version, same
cap-primitives, no additional transitive packages in the locked graph. It is
not a general filesystem sandbox or an asynchronous I/O API. Check the opened
handle type before reading. Retain trusted-directory assumptions for races
and do not claim that all special-device open effects are preventable.

The generic sensitive-value wrapper is now dependency-free. Arbitrary text
sanitization is external; credential references and resolution are deferred
until bootstrap earns them.

### Typed error simplification

Admit [thiserror 2.0.21](https://docs.rs/thiserror/2.0.21/thiserror/) for
config, events, host, native host, managed content, template and workflow.
Derive standard Rust Error and Display instead of maintaining repetitive
implementations. Stable CodedError mappings remain explicit and configured
presentation remains owner-local resources/errors.yaml. Keep custom Debug
where required for sensitive data. Keep the dependency-free core, error identity
and small timer implementation unchanged. The catalogue's existing String
fields named source represent provenance, not chained errors; retain its
manual implementation rather than changing public fields to suit a macro.
No new error framework or code-generation infrastructure. The two added
packages (thiserror and its derive implementation) use the existing
proc-macro2, quote and syn dependencies.

## Current direct dependencies

| Dependency | Role | Boundary |
| --- | --- | --- |
| `tempfile 3.27.0` | isolated temporary test directories | native-host and smoke dev-dependencies only |
| `thiserror 2.0.21` | standard Error/Display derives | selected capability implementations |
| `cap-std 4.0.3` | capability-relative filesystem implementation | `audiacore-host-native` only |
| `cap-fs-ext 4.0.3` | Unix nonblocking capability-relative open | Unix native host only |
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

## Minimal contract decisions

- Use ordinary Path/PathBuf with cap-std containment; no custom path
  normalization or universal resource type. Directory discovery and mutation
  already have cap-std APIs; admit only consumer-required host contracts.
- Keep the small mapping-only template parser: tinytemplate introduces a
  larger template language and borrowed-template lifetime requirements;
  nanotemplate lacks equivalent nested mapping validation. Validate the
  narrow grammar with standard string operations. Reassess maintained
  engines only if real formatting requirements grow.
- Standard Rust file locking is available at the current MSRV. Use it on an
  already scoped file handle for cooperating participants when needed,
  without a custom locking subsystem.
- Retain the current capability-relative atomic write implementation and
  restricted staging guarantees; do not replace it solely to adopt another
  library. Remove unused configuration fingerprints rather than maintain a
  custom hash. Figment/config-rs remain bootstrap qualification candidates.

### Standard implementation qualification (November 2026)

- Use [tempfile 3.27.0](https://docs.rs/tempfile/3.27.0/tempfile/) directly for
  temporary directories in native-host and cross-crate smoke tests. Remove both
  duplicated allocation/cleanup helpers. The dependency is test-only and does
  not change production capability-relative staging. The locked graph adds
  tempfile, fastrand, getrandom and target-specific r-efi.
- Reuse yaml_serde's Mapping duplicate-key validation and typed Value
  deserialization; remove the custom Serde visitor. Non-string catalogue
  scalars now fail instead of being coerced. Type/schema diagnostics from
  from_value may lack original line/column locations; source provenance and
  stable catalogue error variants are retained.
- Keep error code/category validation dependency-free and share one prefix
  mapping. Use the admitted thiserror derive for contextual native I/O errors,
  retaining original OS errors in the source chain.
- Configuration compatibility proof (isolated native Rust consumer):
  Figment 0.10.19 and config-rs 0.15.27 matched recursive table merge, array
  replacement, scalar/table replacement and mixed arrays. Figment's TOML
  provider uses TOML 0.8 and rejected TOML 1.1 multiline inline tables and
  escape syntax. Its already-parsed provider still changed date/time value
  representation. config-rs accepted TOML 1.1 but coerced string, boolean and
  floating-point inputs into integers where current typed TOML rejects
  them. Neither is a drop-in production replacement. Retain the small merge
  over the admitted TOML/Serde types; consider source acquisition separately
  at bootstrap. No candidate dependency or proof code is retained in the
  workspace. This is a targeted native comparison, not full qualification.

## Deferred candidates

- `config-rs`: reconsider when a real application needs file/environment/other config source acquisition. Source acquisition stays outside `audiacore-config`.
- `toml_edit` or another maintained structured editor: reconsider when a concrete Managed Content slice requires format-preserving mutation.
- OpenTelemetry/remote exporters: consider only once a real application needs cross-process telemetry; `tracing` and `tracing-subscriber` are already readmitted in the maintained `audiacore-logging` application-edge crate.
- dynamic loading/WASM/IPC libraries: select only after runtime extension deployment/isolation requirements are concrete.

Reopen this record whenever a direct dependency/action is added, removed, materially upgraded, or becomes stale/vulnerable, or when a target capability reaches implementation and needs ecosystem support.
