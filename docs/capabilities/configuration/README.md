# Configuration

**Implemented:** `audiacore-config`. [Source](../../../crates/audiacore-config/src/) · [integration tests](../../../crates/audiacore-config/tests/resolution.rs)

Resolve ordered, already-acquired TOML layers into a typed `ResolvedConfig<T>` with ordered layer provenance. Later layers override earlier layers.

```rust
use audiacore_config::{ConfigLayerId, ConfigLayers};

let resolved = ConfigLayers::new()
    .merge_toml(ConfigLayerId::new("defaults")?, "[service]\nport = 9000")?
    .merge_toml(ConfigLayerId::new("local")?, "[service]\nport = 9001")?
    .resolve::<MySettings>()?;
```

`MySettings` is a caller-defined `serde::Deserialize` type. Inspect `resolved.value()` and `resolved.layers()`.

**Not yet implemented:** reading files/environment/CLI/network, source watching, application-specific configuration policy. These are core-platform concerns to be earned at the acquisition/bootstrap edge, not already provided by this crate.

Default Debug of ConfigLayers and ResolvedConfig omits values;
ConfigError Debug/Display omit raw parser diagnostics. Layer IDs are diagnostic
metadata and must not contain secrets. Explicit access to values or Error::source
can expose plaintext, so callers must not indiscriminately log error chains or
resolved values. No configuration fingerprint is produced. A future identity
or change-detection requirement must be earned by a consumer and avoid
exposing information about secret-bearing inputs. Credential resolution is deferred to bootstrap. Sensitive<T>
is a redaction marker, not memory zeroization.
