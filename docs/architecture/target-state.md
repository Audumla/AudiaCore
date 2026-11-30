# AudiaCore target state

Status vocabulary: **PROVEN**, **REQUIRED / DEFERRED**, **PARTIAL**, **HYPOTHESIS**, **REJECTED**.

| Capability | Status | Current owner/state |
| --- | --- | --- |
| Core identity + opaque composition seam | PROVEN | `audiacore-core`; includes immutable and explicit mutable access to caller-owned `Application<C>` composition |
| Stable coded errors | PROVEN | `audiacore-errors` |
| Sensitive values | PROVEN | `audiacore-sensitive` |
| Error-message catalogues and templates | PROVEN | `audiacore-template`, `audiacore-error-catalog` |
| Pure reconciliation | PROVEN | `audiacore-reconcile` |
| Config resolution + provenance | PROVEN | `audiacore-config` |
| Config source acquisition | REQUIRED / DEFERRED | AudiaCore configuration edge; exact source contracts still to be earned |
| File/process host contracts | PROVEN | `audiacore-host` |
| Native file/process adapters | PROVEN | `audiacore-host-native` |
| Portable compilation of existing capabilities | REQUIRED / DEFERRED | qualify each additional target when a consumer requires it, before claiming support; native adapters remain native-only |
| Scoped discovery and directory operations | HYPOTHESIS | existing host ownership; admit the smallest operation demonstrated by a consumer |
| Canonical messaging/event foundation | PARTIAL | `audiacore-events` proves envelopes, correlation/causation, sequencing, retention, and cursors; queue/broker delivery must evolve this into one model, not add a parallel engine |
| Workflow transition primitives | PROVEN | `audiacore-workflow` |
| Time/timer primitives | PROVEN | `audiacore-time` |
| Managed Content whole-file slice | PROVEN | `audiacore-managed-content` |
| Managed Content partial/structured ownership | REQUIRED / DEFERRED | higher Managed Content slices |
| Managed Content receipts/prune/restore/compensation | REQUIRED / DEFERRED | higher Managed Content/application boundary |
| Probe / observation | REQUIRED / DEFERRED | sibling capability |
| Software lifecycle | REQUIRED / DEFERRED | sibling capability |
| Application assembly | PROVEN | application/bootstrap-owned explicit typed construction into `Application<C>` |
| External component sourcing | PROVEN | Cargo path and exact-revision Git sources resolved before runtime; locked application dependency graph |
| Component/extension identity + compatibility | REQUIRED / DEFERRED | application/bootstrap edge; add only what real proofs require |
| Managed package lifecycle | REQUIRED / DEFERRED | later software/package edge; separate from composition |
| Durable execution/orchestration | PARTIAL | workflow/events/time primitives only |
| Artifacts / execution output | REQUIRED / DEFERRED | application/runtime edge |
| Messaging implementation adapters (MQTT/NATS/etc.) | REQUIRED / DEFERRED | separate repositories implementing the AudiaCore messaging contract |
| Provider capability contract | REQUIRED / DEFERRED | protocol-neutral portions only if concrete applications require a shared AudiaCore contract |
| ACP-backed provider adapters + negotiation | REQUIRED / DEFERRED | separate ACP/provider repositories depending on AudiaCore |
| MCP / A2A / ASA / protocol control channels | REQUIRED / DEFERRED | separate protocol repositories depending on AudiaCore |
| Logging / tracing (structured application edge) | PROVEN | `audiacore-logging`: execution correlation, coded failures, configurable standard subscriber; restored from Stage 7 |
| Distributed telemetry/export and richer diagnostics | REQUIRED / DEFERRED | higher application/observability edge |
| Runtime dynamic-library loading | HYPOTHESIS | only if deployment requirements justify it |
| WASM plugin runtime | HYPOTHESIS | only if runtime extension/isolation requirements justify it; separate from compile-target portability |
| Global service locator/provider registry | REJECTED | nowhere |
| Generic manager framework | REJECTED | nowhere |

## Application assembly target

```text
built-ins / local directories / external repositories or packages
                -> Cargo/package resolution
                -> compatibility validation where required
                -> concrete typed implementations
                -> explicit application/bootstrap composition
                -> Application<C>
                -> typed runtime collaborators
```

Source location is a build/bootstrap concern, not runtime capability semantics. First-party and external implementations use the same typed contracts after resolution. Capability, component/extension, package/source, and configured instance remain distinct concepts; introduce explicit identities only when a real composition proof needs them.

Stage 9 proved that standard Cargo path and exact-revision Git mechanisms are sufficient for the current external-source requirement. AudiaCore therefore does not own a custom source resolver, package registry, service locator, dependency container, generic composition framework, or universal `Component` lifecycle trait. See `stage9-application-assembly.md` for the permanent proof and validation record.

## Managed Content target

Future Managed Content slices may add structured members, identity-selected collection entries, bounded text contributions, preservation of unrelated content, ownership-aware prune, explicit restore, coordinated changes, verification, compensation, and operation evidence. Each slice must be independently earned; the whole-file slice remains narrow.

## Interoperability target

Providers and ACP/A2A/ASA/MCP/API/control surfaces wrap one canonical application/execution model. They must not create parallel workflow, authority, persistence, status, or diagnostics models.
