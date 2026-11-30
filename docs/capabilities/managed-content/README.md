# Managed Content

**Implemented:** `audiacore-managed-content`, whole-file desired-state management only. [Source](../../../crates/audiacore-managed-content/src/) · [integration tests](../../../crates/audiacore-managed-content/tests/reconciliation.rs) · [cross-crate smoke test](../../../tests/smoke/tests/foundation.rs)

```rust
use audiacore_managed_content::{observe, plan, apply};

let observed = observe(&host, &read_authority, &target)?;
let change = plan(observed, &desired_bytes);
let result = apply(&host, &read_authority, &write_authority, &change)?;
```

`target` is a standard Rust `Path` or `PathBuf`; `desired_bytes` is `Option<Vec<u8>>`. Missing observed file + desired bytes produces `Created`; changed bytes produce `Replaced`; equal bytes `Noop`; `None` desired means **delete the entire target file**.

The observation carries its requested path, authority root and optional bytes. Inspect bytes explicitly with `contents()`. Pure planning consumes the observation, not a separate target, and retains the expected bytes. `apply()` requires both authority roots to match the original observation before any host call, re-observes the expected bytes even for Noop, and rejects stale plans with CON-MCONTENT-001 before mutation. A root mismatch returns CON-MCONTENT-002. This binds a logical path and root, not a physical file or host identity. Callers must use the same storage namespace for observation and application. This is not an atomic compare-and-swap: callers must serialize writers; independent writers and root replacement can race. `apply()` executes through an explicitly-authorised `FileHost`; the standard implementation is `NativeFileHost`. Callers must already own lifecycle responsibility for the **whole file** before using delete/replace. File authority is not ownership evidence.

**Deferred:** structured/partial ownership, preservation of unrelated content, contributor identity, prune/restore, verification, receipts/compensation and multi-resource orchestration. See [roadmap Stage 10](../../architecture/roadmap.md).
