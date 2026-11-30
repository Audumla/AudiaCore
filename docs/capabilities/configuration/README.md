# Configuration

**Implemented:** `audiacore-config`. [Source](../../../crates/audiacore-config/src/) · [integration tests](../../../crates/audiacore-config/tests/resolution.rs)

Resolve ordered, already-acquired TOML layers into a typed `ResolvedConfig<T>` with layer provenance and an exact-input revision. Later layers override earlier layers.

```rust
use audiacore_config::{ConfigLayerId, ConfigLayers};

let resolved = ConfigLayers::new()
    .merge_toml(ConfigLayerId::new("defaults")?, "[service]\nport = 9000")?
    .merge_toml(ConfigLayerId::new("local")?, "[service]\nport = 9001")?
    .resolve::<MySettings>()?;
```

`MySettings` is a caller-defined `serde::Deserialize` type. Inspect `resolved.value()`, `resolved.revision()`, and `resolved.layers()`.

**Not yet implemented:** reading files/environment/CLI/network, source watching, application-specific configuration policy. These are core-platform concerns to be earned at the acquisition/bootstrap edge, not already provided by this crate.

Default Debug of ConfigLayers and ResolvedConfig omits values and revision hashes;
ConfigError Debug/Display omit raw parser diagnostics. Layer IDs are diagnostic
metadata and must not contain secrets. Explicit access to values or Error::source
can expose plaintext, so callers must not indiscriminately log error chains or
resolved values. The revision is an input fingerprint, not a cryptographic digest
or authorization token. Fingerprints derived from secret-bearing inputs may
permit guessing low-entropy values; do not publish them as safe diagnostic or
public metadata. Credential resolution is deferred to bootstrap. Sensitive<T>
is a redaction marker, not memory zeroization.
