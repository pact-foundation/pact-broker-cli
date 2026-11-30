//! `can-i-deploy` and `can-i-merge` honour their dry-run environment variables.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::Command;

const MATRIX: &str = r#"{"summary":{"deployable":false,"reason":"There is a failed verification","success":0,"failed":1,"unknown":0},"notices":[{"type":"error","text":"The verification for the pact between Foo (1) and Bar (2) failed"}],"matrix":[{"consumer":{"name":"Foo","version":{"number":"1"}},"provider":{"name":"Bar","version":{"number":"2"}},"verificationResult":{"success":false}}]}"#;

/// Starts a server that answers every request with a matrix that is not deployable.
fn broker() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut buf = [0u8; 4096];
            let _ = stream.read(&mut buf);
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/hal+json;charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                MATRIX.len(),
                MATRIX
            );
            let _ = stream.write_all(response.as_bytes());
        }
    });
    url
}

fn run(subcommand: &str, extra_args: &[&str], env: &[(&str, &str)]) -> bool {
    let mut command = Command::new(env!("CARGO_BIN_EXE_pact-broker-cli"));
    command
        .args([subcommand, "--pacticipant", "Foo", "--version", "1"])
        .args(["--broker-base-url", &broker()])
        .args(extra_args)
        .env_remove("PACT_BROKER_CAN_I_DEPLOY_DRY_RUN")
        .env_remove("PACT_BROKER_CAN_I_MERGE_DRY_RUN")
        .env_remove("PACT_BROKER_TOKEN")
        .env_remove("PACT_BROKER_USERNAME")
        .env_remove("PACT_BROKER_PASSWORD");
    for (name, value) in env {
        command.env(name, value);
    }
    command.output().unwrap().status.success()
}

fn can_i_deploy(extra_args: &[&str], env: &[(&str, &str)]) -> bool {
    let mut args = vec!["--to-environment", "production"];
    args.extend_from_slice(extra_args);
    run("can-i-deploy", &args, env)
}

#[test]
fn can_i_deploy_fails_when_not_deployable() {
    assert!(!can_i_deploy(&[], &[]));
}

#[test]
fn can_i_deploy_dry_run_flag_suppresses_failure() {
    assert!(can_i_deploy(&["--dry-run"], &[]));
}

#[test]
fn can_i_deploy_dry_run_env_var_suppresses_failure() {
    assert!(can_i_deploy(
        &[],
        &[("PACT_BROKER_CAN_I_DEPLOY_DRY_RUN", "true")]
    ));
}

#[test]
fn can_i_deploy_dry_run_env_var_other_than_true_is_ignored() {
    assert!(!can_i_deploy(
        &[],
        &[("PACT_BROKER_CAN_I_DEPLOY_DRY_RUN", "false")]
    ));
    assert!(!can_i_deploy(
        &[],
        &[("PACT_BROKER_CAN_I_DEPLOY_DRY_RUN", "1")]
    ));
}

#[test]
fn can_i_deploy_dry_run_flag_wins_over_env_var_false() {
    assert!(can_i_deploy(
        &["--dry-run"],
        &[("PACT_BROKER_CAN_I_DEPLOY_DRY_RUN", "false")]
    ));
}

#[test]
fn can_i_merge_dry_run_env_var_suppresses_failure() {
    assert!(!run("can-i-merge", &[], &[]));
    assert!(run("can-i-merge", &["--dry-run"], &[]));
    assert!(run(
        "can-i-merge",
        &[],
        &[("PACT_BROKER_CAN_I_MERGE_DRY_RUN", "true")]
    ));
    assert!(!run(
        "can-i-merge",
        &[],
        &[("PACT_BROKER_CAN_I_DEPLOY_DRY_RUN", "true")]
    ));
}
