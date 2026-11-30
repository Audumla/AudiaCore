//! Narrow host-facility contracts with explicit authority scopes.
//!
//! This crate defines permission-bearing boundaries only. It never performs
//! native I/O and does not aggregate facilities into a global host object.

mod error;
pub mod file;
pub mod process;

pub use file::{FileAuthorityError, FileHost, FileReadAuthority, FileWriteAuthority};
pub use process::{
    ProcessAuthority, ProcessChild, ProcessContractError, ProcessExit, ProcessHost, ProcessRequest,
    ProcessStdio,
};
