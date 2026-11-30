# Rust coding standard

AudiaCore follows conventional Rust development. The Rust edition and pinned
toolchain in the workspace determine the applicable language and formatting
rules. Use these upstream references rather than inventing a parallel standard:

- [Rust Style Guide](https://doc.rust-lang.org/style-guide/) and rustfmt.
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/), including
  [naming](https://rust-lang.github.io/api-guidelines/naming.html).
- [Cargo package layout](https://doc.rust-lang.org/cargo/guide/project-layout.html)
  and [Rust test organization](https://doc.rust-lang.org/book/ch11-03-test-organization.html).

The rules below are AudiaCore-specific choices where Rust permits alternatives.
The [layer lock](layer-lock.md) governs architectural ownership; the
[dependency policy](dependencies.md) governs dependency admission.

## Naming

| Item | Convention | Example |
| --- | --- | --- |
| Cargo package and package directory | kebab-case, matching names | `audiacore-host-native` |
| Rust crate import | snake_case (Cargo translates hyphens) | `audiacore_host_native` |
| Modules, source files and module directories | snake_case | `file_store.rs` |
| Functions, methods, fields, variables, macros | snake_case | `read_optional` |
| Types, traits, enum variants | UpperCamelCase | `FileReadAuthority`, `FileHost` |
| Constants, statics | SCREAMING_SNAKE_CASE | `TEMP_COUNTER` |
| Cargo integration-test target files, examples, binaries, benchmarks | kebab-case | `process-host.rs` |
| Test-support and private unit-test modules | snake_case | `unit/file_store.rs` |
| Repository prose and script names | kebab-case; conventional filenames unchanged | `coding-standard.md`, `Cargo.toml` |

Use domain terminology consistently, not generic suffixes such as Manager,
Helper, Util or Service unless they describe an actual responsibility. Name
tests for observable behavior or the invariant being verified. Follow the
standard Rust meaning of `new`, `from_`, `as_`, `to_`, `into_`, `try_`,
`is_` and `*_mut`; do not add a redundant `get_` prefix to ordinary accessors.
Keep existing stable public names, protocol vocabulary and error codes unless
an intentional API change is accepted.

## Modules and public API

- Split source files by cohesive responsibility, not an arbitrary line count.
  Keep a small cohesive implementation in one file when that reads better.
- Use normal Rust module files (`file.rs`, with `file/` for its children).
  `lib.rs` declares the crate API and may contain a small implementation.
- Public modules are appropriate for independently useful capability families
  (for example, `audiacore_host::file` and `audiacore_host::process`).
  A public item in a public module does not also require a root re-export.
  Retain existing root re-exports for source compatibility and convenience.
- Keep implementation details private. Use the narrowest visibility needed
  within the crate. Do not create forwarding wrappers, facades, extra layers
  or extra crates solely for file organization.
- Keep owned error types, stable code constants, and their error trait
  implementations in an owner-local `error.rs` where applicable. A crate whose
  purpose is stable error identity may keep that implementation in `lib.rs`.
  Owner-local `resources/errors.yaml` remains the canonical presentation catalogue
  where a coded-error contract exists; do not invent a code for a native
  source error solely to satisfy layout. Use admitted thiserror derives where
  they remove boilerplate without changing error identity, public fields or
  source-chain semantics. Display is a developer diagnostic, not a second
  configurable message catalogue.
- Prefer the standard library and admitted dependencies, ordinary Rust traits,
  explicit ownership and typed `Result` errors. Preserve the existing authority
  and sensitive-data boundaries. Document public APIs, invariants, errors and
  panic/safety requirements where relevant. Use rustdoc examples when useful.

## Test isolation

```text
crates/audiacore-example/
├── Cargo.toml
├── resources/
│   └── errors.yaml             # if the crate owns coded errors
├── src/
│   ├── lib.rs
│   ├── error.rs
│   └── file_store.rs
└── tests/
    ├── file-contract.rs        # public API integration target
    ├── common/
    │   └── mod.rs             # shared integration fixtures
    └── unit/
        └── file_store.rs      # private implementation tests
```

Production data belongs in owner-local `resources/`; test-only data belongs
in `tests/fixtures/` when needed. Use standard Cargo packaging and
`include_str!` for compile-time inclusion when required; no implicit resource
loader or runtime discovery.

Production `src/` contains no test implementations or fixtures. Public API
tests are automatically discovered by Cargo in package `tests/`; cross-crate
smoke tests use the test-only workspace member `tests/smoke`. Test-only
dependencies belong in `[dev-dependencies]`, not the production dependency
graph.

Private-state tests remain unit tests even though their files are physically
separate. Declare them in their owning production module as a conditional
child; for a module directly under `src/`:

```rust
#[cfg(test)]
#[path = "../tests/unit/file_store.rs"]
mod tests;
```

The child file can use `super::*` to reach private implementation details.
For nested modules use the correct relative path. Do not make production
fields or constructors public just to test them. Cargo does not discover
nested `tests/unit/` files as integration targets; the conditional module
declaration compiles them only with the unit-test harness. Rustdoc examples
and compile-fail doctests remain with the documented API.

## Build and review

Use the pinned rustfmt and Clippy defaults rather than a separate formatter or
blanket lint suppressions. A suppression must be narrowly justified. Rustc
and Clippy enforce identifier casing; the repository layout check enforces
the file conventions and simple test-module placement. It is not a Rust
parser or a substitute for code review.

```sh
cargo build --workspace --locked
cargo build --workspace --release --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
python3 scripts/check-dependency-admission.py
bash scripts/revalidate.sh
cargo deny --all-features check advisories licenses sources
```

Normal debug and release builds exclude test targets and conditional unit-test
modules; `cargo test` intentionally compiles them. All changes must retain
architectural gates and pass the supported Ubuntu, macOS and Windows CI
matrix. No additional dependency or public abstraction is justified merely
by this standard.

For capability acceptance, test error paths, invalid inputs, boundary values,
and actual effect counts where an implementation promises no effects. Use
platform-specific native tests for OS behavior and compile-fail examples for
ownership contracts. Cargo metadata checks direct dependency edges; textual
source guards supplement, but cannot prove, behavioral or security properties.
