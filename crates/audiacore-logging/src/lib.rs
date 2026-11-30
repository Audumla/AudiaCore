//! Structured application-edge logging and tracing for AudiaCore.
//!
//! This is the maintained implementation of the Stage 7 tracing decision.
//! AudiaCore capabilities can remain logging-agnostic while the composition
//! edge attaches stable execution identity and error codes to operations.
//!
//! Applications choose when/if to install a tracing subscriber; this library
//! never sets a global subscriber. Other subscriber implementations can be
//! used in place of the standard formatting subscriber.
//!
//! A sensitive value is NOT automatically redacted if the caller deliberately
//! extracts and logs its inner plaintext. Log only explicitly safe fields.

use audiacore_core::{ApplicationId, ExecutionContext};
use audiacore_errors::CodedError;
use tracing::{Span, error, info_span};
use tracing_subscriber::{filter::LevelFilter, fmt::MakeWriter};

/// Stable span fields for application execution, independent of the operation.
pub fn execution_span(application: &ApplicationId, execution: &ExecutionContext) -> Span {
    info_span!(
        "audiacore.execution",
        application_id = %application,
        execution_id = %execution.execution_id(),
        correlation_id = %execution.correlation_id(),
    )
}

/// Report a typed error without interpolating its raw diagnostic text.
/// The operation identifier is caller-owned and should not contain secrets.
pub fn log_coded_failure<E: CodedError + ?Sized>(
    application: &ApplicationId,
    execution: &ExecutionContext,
    operation: &'static str,
    source: &E,
) {
    let code = source.code();
    error!(
        application_id = %application,
        execution_id = %execution.execution_id(),
        correlation_id = %execution.correlation_id(),
        operation,
        error_code = code.as_str(),
        error_category = code.category().as_str(),
        "operation failed"
    );
}

/// Standard human-readable stderr subscriber. Caller chooses whether and how
/// to install it; no ambient/global initialization happens in this crate.
pub fn stderr_subscriber(max_level: LevelFilter) -> impl tracing::Subscriber + Send + Sync {
    subscriber_with_writer(max_level, std::io::stderr)
}

/// Standard formatted subscriber with an injected writer, useful for logs
/// captured by an app, tests, or a process-specific file handler.
///
/// For richer filtering, JSON output, or OpenTelemetry, applications may
/// construct their own tracing-compatible subscriber instead.
pub fn subscriber_with_writer<W>(
    max_level: LevelFilter,
    writer: W,
) -> impl tracing::Subscriber + Send + Sync
where
    W: for<'writer> MakeWriter<'writer> + Send + Sync + 'static,
{
    tracing_subscriber::fmt()
        .with_max_level(max_level)
        .with_ansi(false)
        .with_writer(writer)
        .finish()
}

pub use tracing_subscriber::filter::LevelFilter as LogLevelFilter;
