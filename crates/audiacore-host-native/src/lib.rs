//! Native implementations of narrow AudiaCore host contracts.
//!
//! Native effects live here behind reusable host contracts. This crate owns no
//! policy or higher-level runtime semantics.

mod file;
mod file_store;
mod process;

pub use file::{NativeFileHost, NativeHostError};
pub use process::{NativeProcess, NativeProcessError, NativeProcessHost};
