#![cfg(any(
    feature = "note_on",
    feature = "out_on",
    feature = "view_on",
    feature = "time_on"
))]

use std::process::{Command, Output};

const CHILD_ENV: &str = "UT_OUTPUT_CHILD";

fn run_child(child_test: &str) -> Output {
    let exe = std::env::current_exe().expect("current test executable");
    Command::new(exe)
        .args(["--exact", "--nocapture", "--test-threads=1", child_test])
        .env(CHILD_ENV, child_test)
        .output()
        .expect("run child test")
}

#[cfg(feature = "note_on")]
#[test]
fn note_writes_to_stderr() {
    let output = run_child("note_child");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stdout.contains("[NOTE]"));
    assert!(stderr.contains("[NOTE] hello 42"));
}

#[cfg(feature = "note_on")]
#[test]
fn note_child() {
    if std::env::var(CHILD_ENV).ok().as_deref() != Some("note_child") {
        return;
    }
    ut::ut_note!("hello {}", 42);
}

#[cfg(feature = "out_on")]
#[test]
fn out_writes_to_stdout_and_stderr() {
    let output = run_child("out_child");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stdout.contains("out-aout-b\n"));
    assert!(stderr.contains("err-aerr-b\n"));
    assert!(!stdout.contains("err-a"));
    assert!(!stderr.contains("out-a"));
}

#[cfg(feature = "out_on")]
#[test]
fn out_child() {
    if std::env::var(CHILD_ENV).ok().as_deref() != Some("out_child") {
        return;
    }
    ut::ut_out!("out-a");
    ut::ut_outln!("out-b");
    ut::ut_outerr!("err-a");
    ut::ut_outerrln!("err-b");
}

#[cfg(feature = "view_on")]
#[test]
fn view_writes_to_stderr() {
    let output = run_child("view_child");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stdout.contains("[VIEW]"));
    assert!(stderr.contains("[VIEW] \"value\" => 7"));
    assert!(stderr.contains("[VIEW] \"9\" => 9"));
}

#[cfg(feature = "view_on")]
#[test]
fn view_child() {
    if std::env::var(CHILD_ENV).ok().as_deref() != Some("view_child") {
        return;
    }
    ut::ut_view!("value", 7);
    ut::ut_view!(9);
}

#[cfg(feature = "time_on")]
#[test]
fn time_writes_to_stderr() {
    let output = run_child("time_child");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stdout.contains("[TIME]"));
    assert!(stderr.contains("[TIME] [label] took: "));
    assert!(stderr.contains("[TIME] [2 + 2] took: "));
}

#[cfg(feature = "time_on")]
#[test]
fn time_child() {
    if std::env::var(CHILD_ENV).ok().as_deref() != Some("time_child") {
        return;
    }
    let _ = ut::ut_time!("label", 1 + 1);
    let _ = ut::ut_time!(2 + 2);
}
