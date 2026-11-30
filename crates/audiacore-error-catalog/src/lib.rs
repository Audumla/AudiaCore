//! Caller-owned configured error definitions and rendering.
//!
//! Stable error code/category identity remains in `audiacore-errors`. This crate
//! owns caller-supplied canonical messages, resolutions, and definition-source
//! provenance. It performs no discovery or I/O and keeps no global registry.

mod catalogue;
mod error;

pub use catalogue::{ErrorCatalogue, ErrorDefinition, RenderedError};
pub use error::ErrorCatalogueError;
