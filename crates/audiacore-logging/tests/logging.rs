use std::{
    io::{self, Write},
    sync::{Arc, Mutex},
};

use audiacore_core::{ApplicationId, CorrelationId, ExecutionContext, ExecutionId};
use audiacore_errors::{CodedError, ErrorCode};
use audiacore_sensitive::Sensitive;

use audiacore_logging::*;

#[derive(Clone)]
struct Capture(Arc<Mutex<Vec<u8>>>);

impl Write for Capture {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

struct ExampleFailure;
impl CodedError for ExampleFailure {
    fn code(&self) -> ErrorCode {
        ErrorCode::new("IO-LOGGING-001")
    }
}

#[test]
fn logs_correlated_success_and_coded_failure_without_secrets() {
    let captured = Arc::new(Mutex::new(Vec::new()));
    let sink = captured.clone();
    let subscriber = subscriber_with_writer(LogLevelFilter::INFO, move || Capture(sink.clone()));
    let app = ApplicationId::new("integration").unwrap();
    let execution = ExecutionContext::new(
        ExecutionId::new("execution-1").unwrap(),
        CorrelationId::new("correlation-1").unwrap(),
    );
    let secret = Sensitive::new("never-log-this-token".to_string());

    tracing::subscriber::with_default(subscriber, || {
        let span = execution_span(&app, &execution);
        let _entered = span.enter();
        tracing::info!(result = "Created", "managed content applied");
        tracing::info!(token = ?secret, "secret was redacted");
        log_coded_failure(&app, &execution, "managed_content.apply", &ExampleFailure);
    });

    let log = String::from_utf8(captured.lock().unwrap().clone()).unwrap();
    for expected in [
        "audiacore.execution",
        "application_id=integration",
        "execution_id=execution-1",
        "correlation_id=correlation-1",
        "result=\"Created\"",
        "error_code=\"IO-LOGGING-001\"",
        "error_category=\"io\"",
        "operation=\"managed_content.apply\"",
        "[REDACTED]",
    ] {
        assert!(
            log.contains(expected),
            "missing {expected} from captured log: {log}"
        );
    }
    assert!(!log.contains("never-log-this-token"));
}

#[test]
fn level_filter_omits_debug_without_dropping_errors() {
    let captured = Arc::new(Mutex::new(Vec::new()));
    let sink = captured.clone();
    let subscriber = subscriber_with_writer(LogLevelFilter::WARN, move || Capture(sink.clone()));
    tracing::subscriber::with_default(subscriber, || {
        tracing::debug!("should not appear");
        let app = ApplicationId::new("warn-app").unwrap();
        let execution = ExecutionContext::new(
            ExecutionId::new("warn-execution").unwrap(),
            CorrelationId::new("warn-correlation").unwrap(),
        );
        let span = execution_span(&app, &execution);
        let _entered = span.enter();
        log_coded_failure(&app, &execution, "test.failed", &ExampleFailure);
    });

    let log = String::from_utf8(captured.lock().unwrap().clone()).unwrap();
    assert!(!log.contains("should not appear"));
    assert!(log.contains("operation failed"));
    assert!(log.contains("application_id=warn-app"));
    assert!(log.contains("execution_id=warn-execution"));
    assert!(log.contains("correlation_id=warn-correlation"));
}

#[test]
fn failure_code_and_category_are_derived_from_one_observation() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    struct ChangingCode(AtomicUsize);
    impl CodedError for ChangingCode {
        fn code(&self) -> ErrorCode {
            if self.0.fetch_add(1, Ordering::Relaxed) == 0 {
                ErrorCode::new("IO-LOGGING-001")
            } else {
                ErrorCode::new("VAL-LOGGING-001")
            }
        }
    }
    let error = ChangingCode(AtomicUsize::new(0));
    let captured = Arc::new(Mutex::new(Vec::new()));
    let sink = captured.clone();
    let subscriber = subscriber_with_writer(LogLevelFilter::ERROR, move || Capture(sink.clone()));
    let app = ApplicationId::new("test").unwrap();
    let execution = ExecutionContext::new(
        ExecutionId::new("exec").unwrap(),
        CorrelationId::new("corr").unwrap(),
    );
    tracing::subscriber::with_default(subscriber, || {
        log_coded_failure(&app, &execution, "test", &error);
    });
    assert_eq!(error.0.load(Ordering::Relaxed), 1);
    let log = String::from_utf8(captured.lock().unwrap().clone()).unwrap();
    assert!(log.contains("error_code=\"IO-LOGGING-001\""));
    assert!(log.contains("error_category=\"io\""));
}
