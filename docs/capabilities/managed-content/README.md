# Managed Content

**Implemented:** `audiacore-managed-content`, whole-file desired-state management only. [Source](../../../crates/audiacore-managed-content/src/) · [integration tests](../../../crates/audiacore-managed-content/tests/reconciliation.rs) · [cross-crate smoke test](../../../tests/smoke/tests/foundation.rs)

```rust
use audiacore_managed_content::{observe, plan, apply};

let observed = observe(&host, &read_authority, &target)?;
let change = plan(&target, &observed, &desired_bytes);
let result = apply(&host, &read_authority, &write_authority, &change)?;
```

`target` is a `ManagedContentTarget`; `desired_bytes` is `Option<Vec<u8>>`. Missing observed file + desired bytes produces `Created`; changed bytes produce `Replaced`; equal bytes `Noop`; `None` desired means **delete the entire target file**.

The plan is pure and retains the observed bytes. `apply()` requires explicit read and write authorities with matching root paths, re-observes the expected bytes even for Noop, and rejects stale plans with CON-MCONTENT-001 before mutation. A root mismatch returns CON-MCONTENT-002. This is not an atomic compare-and-swap: callers must serialize writers; independent writers and root replacement can race. `apply()` executes through an explicitly-authorised `FileHost`; the standard implementation is `NativeFileHost`. Callers must already own lifecycle responsibility for the **whole file** before using delete/replace. File authority is not ownership evidence.

**Deferred:** structured/partial ownership, preservation of unrelated content, contributor identity, prune/restore, verification, receipts/compensation and multi-resource orchestration. See [roadmap Stage 10](../../architecture/roadmap.md).
