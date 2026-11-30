use audiacore_host::{ProcessAuthority, ProcessChild, ProcessHost, ProcessRequest, ProcessStdio};
use audiacore_host_native::{NativeProcessError, NativeProcessHost};
use audiacore_sensitive::Sensitive;
use std::{ffi::OsString, thread, time::Duration};
use std::{fs, io::Read, path::PathBuf};

const PROBE_MODE: &str = "AUDIACORE_NATIVE_PROCESS_PROBE";
const PROBE_VALUE: &str = "AUDIACORE_NATIVE_PROCESS_VALUE";

fn self_program() -> PathBuf {
    std::env::current_exe().unwrap()
}

fn self_authority() -> ProcessAuthority {
    ProcessAuthority::new([self_program()]).unwrap()
}

fn probe_request(mode: &str) -> ProcessRequest {
    ProcessRequest::new(self_program())
        .unwrap()
        .arg("native_process_probe")
        .arg("--nocapture")
        .stdin(ProcessStdio::Null)
        .env_secret(PROBE_MODE, Sensitive::new(OsString::from(mode)))
        .unwrap()
}

#[test]
fn native_process_probe() {
    let Some(mode) = std::env::var_os(PROBE_MODE) else {
        return;
    };

    match mode.to_string_lossy().as_ref() {
        "environment" => {
            let value = std::env::var_os(PROBE_VALUE).unwrap_or_default();
            println!("AUDIACORE_PROBE_VALUE={}", value.to_string_lossy());
            println!(
                "AUDIACORE_PROBE_PATH_PRESENT={}",
                std::env::var_os("PATH").is_some()
            );
        }
        "eof" => {
            let mut input = Vec::new();
            std::io::stdin().read_to_end(&mut input).unwrap();
        }
        "sleep" => thread::sleep(Duration::from_secs(30)),
        other => panic!("unknown native process probe mode: {other}"),
    }
}

#[test]
fn unauthorized_program_is_rejected_before_spawn() {
    let program = self_program();
    let authority = ProcessAuthority::new(std::iter::empty()).unwrap();
    let request = ProcessRequest::new(program).unwrap();

    match NativeProcessHost.spawn(&authority, request) {
        Err(error) => assert!(matches!(error, NativeProcessError::ProgramNotAuthorized(_))),
        Ok(mut child) => {
            let _ = child.kill();
            panic!("unauthorized process was spawned");
        }
    }
}

#[test]
fn non_directory_working_directory_is_rejected_before_spawn() {
    let path = std::env::temp_dir().join(format!(
        "audiacore-process-working-file-{}",
        std::process::id()
    ));
    let _ = fs::remove_file(&path);
    fs::write(&path, b"not a directory").unwrap();
    let request = ProcessRequest::new(self_program())
        .unwrap()
        .current_dir_path(&path)
        .unwrap();

    match NativeProcessHost.spawn(&self_authority(), request) {
        Err(error) => assert!(matches!(
            error,
            NativeProcessError::CurrentDirNotDirectory(_)
        )),
        Ok(mut child) => {
            let _ = child.kill();
            panic!("process was spawned with a non-directory working path");
        }
    }
    fs::remove_file(path).unwrap();
}

#[test]
fn explicit_environment_and_piped_output_work_without_ambient_path() {
    let request = probe_request("environment")
        .env_secret(
            PROBE_VALUE,
            Sensitive::new(OsString::from("explicit-value")),
        )
        .unwrap();
    let mut child = NativeProcessHost.spawn(&self_authority(), request).unwrap();
    let mut stdout = child.take_stdout().unwrap();
    let mut output = String::new();
    stdout.read_to_string(&mut output).unwrap();
    let exit = child.wait().unwrap();

    assert!(exit.success(), "probe failed with output: {output}");
    assert!(output.contains("AUDIACORE_PROBE_VALUE=explicit-value"));
    assert!(output.contains("AUDIACORE_PROBE_PATH_PRESENT=false"));
}

#[test]
fn wait_closes_owned_stdin() {
    let request = probe_request("eof")
        .stdin(ProcessStdio::Pipe)
        .stdout(ProcessStdio::Null)
        .stderr(ProcessStdio::Null);
    let mut child = NativeProcessHost.spawn(&self_authority(), request).unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    thread::spawn(move || {
        tx.send(child.wait().unwrap().success()).unwrap();
    });
    assert!(rx.recv_timeout(Duration::from_secs(10)).unwrap());
}

#[test]
fn live_direct_child_can_be_observed_killed_and_reaped() {
    let request = probe_request("sleep")
        .stdout(ProcessStdio::Null)
        .stderr(ProcessStdio::Null);
    let mut child = NativeProcessHost.spawn(&self_authority(), request).unwrap();

    assert!(child.try_wait().unwrap().is_none());
    child.kill().unwrap();
    let exit = child.wait().unwrap();
    assert!(!exit.success());
}
