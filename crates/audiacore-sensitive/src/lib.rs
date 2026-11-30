//! Explicit sensitive-value handling with deterministic redaction and no I/O.

mod error;
pub use error::SensitiveError;

use std::fmt;

#[derive(Clone, PartialEq, Eq)]
pub struct Sensitive<T>(T);

impl<T> Sensitive<T> {
    pub const fn new(value: T) -> Self {
        Self(value)
    }

    pub const fn expose(&self) -> &T {
        &self.0
    }

    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<T> fmt::Debug for Sensitive<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Sensitive([REDACTED])")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SensitiveKey(String);

impl SensitiveKey {
    pub fn new(value: impl Into<String>) -> Result<Self, SensitiveError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(SensitiveError::EmptyKey);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

pub fn redact_text(mut text: String, values: &[Sensitive<String>]) -> String {
    for value in values {
        if !value.expose().is_empty() {
            text = text.replace(value.expose(), "[REDACTED]");
        }
    }
    text
}
