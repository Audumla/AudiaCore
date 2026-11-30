use audiacore_errors::CodedError;
use audiacore_host::*;
use audiacore_sensitive::Sensitive;
use std::{ffi::OsString, path::PathBuf};

fn absolute_root() -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(r"C:\audiacore-test")
    } else {
        PathBuf::from("/audiacore-test")
    }
}

fn absolute_program() -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(r"C:\audiacore-test\tool.exe")
    } else {
        PathBuf::from("/audiacore-test/tool")
    }
}

#[test]
fn read_and_write_authorities_keep_grants_distinct() {
    let root = absolute_root();
    let read = FileReadAuthority::new(root.clone()).unwrap();
    let write = FileWriteAuthority::new(root.clone()).unwrap();

    assert_eq!(read.root(), root.as_path());
    assert_eq!(write.root(), root.as_path());
}

#[test]
fn relative_file_roots_are_rejected_with_stable_identity() {
    let error = FileReadAuthority::new("relative/root").unwrap_err();
    assert_eq!(error.code().as_str(), "VAL-HOST-FILE-001");
}

#[test]
fn process_authority_is_an_absolute_allow_list() {
    let program = absolute_program();
    let authority = ProcessAuthority::new([program.clone(), program.clone()]).unwrap();
    assert_eq!(authority.programs().len(), 1);
    assert!(authority.programs().contains(&program));

    let error = ProcessAuthority::new([PathBuf::from("relative/tool")]).unwrap_err();
    assert_eq!(error.code().as_str(), "VAL-HOST-PROCESS-001");
}

#[test]
fn process_request_defaults_are_explicit_and_secret_safe() {
    let request = ProcessRequest::new(absolute_program())
        .unwrap()
        .env_secret(
            "TOKEN",
            Sensitive::new(OsString::from("never-log-this-value")),
        )
        .unwrap();

    assert!(!request.inherits_environment());
    assert_eq!(request.stdin_mode(), ProcessStdio::Pipe);
    assert_eq!(request.stdout_mode(), ProcessStdio::Pipe);
    assert_eq!(request.stderr_mode(), ProcessStdio::Pipe);

    let debug = format!("{request:?}");
    assert!(debug.contains("TOKEN"));
    assert!(!debug.contains("never-log-this-value"));
}

#[test]
fn process_request_rejects_relative_paths_and_empty_env_keys() {
    let relative_program = ProcessRequest::new("relative/tool").unwrap_err();
    assert_eq!(relative_program.code().as_str(), "VAL-HOST-PROCESS-001");

    let relative_dir = ProcessRequest::new(absolute_program())
        .unwrap()
        .current_dir_path("relative/work")
        .unwrap_err();
    assert_eq!(relative_dir.code().as_str(), "VAL-HOST-PROCESS-002");

    let empty_key = ProcessRequest::new(absolute_program())
        .unwrap()
        .env_secret("", Sensitive::new(OsString::from("value")))
        .unwrap_err();
    assert_eq!(empty_key.code().as_str(), "VAL-HOST-PROCESS-003");
}

#[test]
fn public_capability_namespaces_preserve_root_api() {
    let authority: audiacore_host::file::FileReadAuthority =
        audiacore_host::FileReadAuthority::new(absolute_root()).unwrap();
    assert_eq!(authority.root(), absolute_root());
    let request: audiacore_host::process::ProcessRequest =
        audiacore_host::ProcessRequest::new(absolute_program()).unwrap();
    assert_eq!(request.program(), absolute_program());
}

#[test]
fn request_debug_omits_argument_contents_but_execution_retains_them() {
    let request = ProcessRequest::new(absolute_program())
        .unwrap()
        .arg("--token=synthetic-private");
    assert!(!format!("{request:?}").contains("synthetic-private"));
    assert!(format!("{request:?}").contains("argument_count: 1"));
    assert_eq!(
        request.args(),
        &[OsString::from("--token=synthetic-private")]
    );
}
