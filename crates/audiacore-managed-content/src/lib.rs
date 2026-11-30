//! Managed Content capability — whole-file desired-state slice.
//!
//! The target capability family is Managed Content. This implementation proves
//! only whole-file desired-state reconciliation over narrow file-host
//! authority: observe optional bytes, plan desired presence through the pure
//! reconciliation layer, and apply one resulting whole-file effect.
//!
//! This slice does not parse structured formats, manage partial contributions,
//! prove ownership of pre-existing files, prune or restore contributions,
//! coordinate multiple resources, watch files, retry operations, schedule work,
//! or provide multi-writer concurrency guarantees. Those semantics must be
//! earned by later Managed Content slices without weakening this boundary.
//!
//! `desired = None` means deletion of the entire target file. Callers must only
//! use this whole-file slice where lifecycle responsibility has already been
//! explicitly delegated. File authority permits an effect; it is not semantic
//! ownership evidence.

mod apply;
mod error;
mod plan;

pub use apply::{ManagedContentApplyResult, apply, observe};
pub use error::ManagedContentError;
pub use plan::{ManagedContentObservation, ManagedContentPlan, plan};
