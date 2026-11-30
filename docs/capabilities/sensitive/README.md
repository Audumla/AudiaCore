# Sensitive values

**Implemented:** `audiacore-sensitive`. [Source](../../../crates/audiacore-sensitive/src/lib.rs) · [integration tests](../../../crates/audiacore-sensitive/tests/redaction.rs)

Wrap values in `Sensitive<T>` to prevent accidental plaintext exposure in debug formatting. Revealing a value is an explicit call to `expose()` or `into_inner()`.

```rust
use audiacore_sensitive::Sensitive;

let token = Sensitive::new(String::from("private-token"));
// Token access is explicit:
let value = token.expose();
```

**Boundary:** only explicit diagnostic protection. This wrapper neither zeroizes memory nor discovers, classifies, or sanitizes arbitrary data. Do not log exposed values. Credential references/resolution belong to future application bootstrap work; secure credential storage, text sanitization, and DLP are separate security capabilities, not foundation obligations.
