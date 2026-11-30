//! Ordered in-memory configuration resolution with exact-input provenance.
//!
//! This crate parses and merges configuration content already acquired by an
//! application edge. It never discovers files, reads environment variables,
//! performs I/O, or owns policy semantics.

mod error;
mod layers;

pub use error::ConfigError;
pub use layers::{ConfigLayerId, ConfigLayers, ConfigRevision, ResolvedConfig};
