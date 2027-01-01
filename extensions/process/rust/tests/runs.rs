//! Programs run through the loader, as a host calls them.

use xetal_ext_loader::{CallError, Registry};
use xetal_ext_sdk::{Array, ArrayData, Value};

fn registry() -> Registry {
    let mut r = Registry::default();
    r.load_static(xetal_ext_process::__xetal_extension::descriptor)
        .unwrap();
    r
}

fn call(r: &Registry, f: &str, args: &[Value]) -> Value {
    r.call("process", f, args).unwrap()
}

fn text(s: &str) -> Value {
    Value::Text(s.into())
}

/// A spec for a program and its arguments.
fn command(r: &Registry, program: &str, args: &[&str]) -> Value {
    let spec = call(r, "spec", &[text(program)]);
    let spec = call(r, "args", &[spec, text(&args.concat())]);
    let lengths: Vec<f64> = args.iter().map(|a| a.chars().count() as f64).collect();
    let lengths = Value::Array(Array::vector(ArrayData::Float(lengths)).unwrap());
    call(r, "lengths", &[spec, lengths])
}

/// A spec for `sh -c SCRIPT`.
fn sh(r: &Registry, script: &str) -> Value {
    command(r, "sh", &["-c", script])
}

fn code(e: &CallError) -> &str {
    e.chosen_code().unwrap_or("")
}

#[test]
fn a_program_runs_and_reports() {
    let r = registry();
    let spec = sh(&r, "cat; echo oops >&2; exit 3");
    let spec = call(&r, "input", &[spec, text("hello")]);
    let run = call(&r, "start", &[spec]);
    assert_eq!(call(&r, "wait", std::slice::from_ref(&run)), Value::Int(3));
    assert_eq!(call(&r, "why", std::slice::from_ref(&run)), text("exit"));
    assert_eq!(
        call(&r, "status", std::slice::from_ref(&run)),
        Value::Int(3)
    );
    assert_eq!(call(&r, "out", std::slice::from_ref(&run)), text("hello"));
    assert_eq!(call(&r, "err", std::slice::from_ref(&run)), text("oops\n"));
    assert_eq!(call(&r, "cut", std::slice::from_ref(&run)), Value::Int(0));
    assert!(matches!(call(&r, "seconds", std::slice::from_ref(&run)), Value::Float(s) if s >= 0.0));
    assert_eq!(call(&r, "free", std::slice::from_ref(&run)), run);
    let gone = r.call("process", "out", &[run]).unwrap_err();
    assert_eq!(code(&gone), "no-handle");
}

#[test]
fn bytes_go_in_and_come_out_as_they_are() {
    let r = registry();
    let all: Vec<u8> = (0..=255).collect();
    let spec = call(&r, "spec", &[text("cat")]);
    let input = Value::Array(Array::bytes(all.clone()).unwrap());
    let spec = call(&r, "input_bytes", &[spec, input]);
    let run = call(&r, "start", &[spec]);
    assert_eq!(call(&r, "wait", std::slice::from_ref(&run)), Value::Int(0));
    assert_eq!(
        call(&r, "out_bytes", std::slice::from_ref(&run)),
        Value::Array(Array::vector(ArrayData::Byte(all)).unwrap())
    );
    assert_eq!(
        call(&r, "err_bytes", std::slice::from_ref(&run)),
        Value::Array(Array::bytes(Vec::new()).unwrap())
    );
    call(&r, "free", &[run]);
}

#[test]
fn arguments_are_not_split_or_expanded() {
    let r = registry();
    let spec = command(&r, "printf", &["[%s]", "a b", "", "$HOME *", "\u{e9}"]);
    let run = call(&r, "start", &[spec]);
    call(&r, "wait", std::slice::from_ref(&run));
    assert_eq!(
        call(&r, "out", std::slice::from_ref(&run)),
        text("[a b][][$HOME *][\u{e9}]")
    );
    call(&r, "free", &[run]);
    let spec = call(&r, "spec", &[text("true")]);
    let spec = call(&r, "args", &[spec, text("abc")]);
    let two = Value::Array(Array::vector(ArrayData::Float(vec![1.0, 1.0])).unwrap());
    let bad = r.call("process", "lengths", &[spec, two]).unwrap_err();
    assert_eq!(code(&bad), "bad-lengths");
}

#[test]
fn directory_and_environment() {
    let r = registry();
    let spec = sh(&r, "pwd; echo \"$PR_A|${HOME-unset}\"");
    let spec = call(&r, "dir", &[spec, text("/")]);
    let spec = call(&r, "set", &[spec, text("PR_A=x=y")]);
    let spec = call(&r, "unset", &[spec, text("HOME")]);
    let run = call(&r, "start", &[spec]);
    call(&r, "wait", std::slice::from_ref(&run));
    assert_eq!(
        call(&r, "out", std::slice::from_ref(&run)),
        text("/\nx=y|unset\n")
    );
    call(&r, "free", &[run]);
    let spec = call(&r, "spec", &[text("true")]);
    let bad = r
        .call("process", "set", &[spec, text("NOEQUALS")])
        .unwrap_err();
    assert_eq!(code(&bad), "bad-name");
}

#[test]
fn what_cannot_start_is_an_error_with_a_code() {
    let r = registry();
    let spec = call(&r, "spec", &[text("no-such-program-xyzzy")]);
    let e = r.call("process", "start", &[spec]).unwrap_err();
    assert_eq!(code(&e), "no-program");
    assert!(e.to_string().contains("no such program"), "{e}");
    let spec = call(&r, "spec", &[text("true")]);
    let spec = call(&r, "dir", &[spec, text("/no/such/dir")]);
    let e = r.call("process", "start", &[spec]).unwrap_err();
    assert_eq!(code(&e), "no-directory");
    let e = r.call("process", "spec", &[text("")]).unwrap_err();
    assert_eq!(code(&e), "bad-program");
    let e = r
        .call("process", "start", &[Value::Int(999_999)])
        .unwrap_err();
    assert_eq!(code(&e), "no-handle");
}

#[test]
fn a_timeout_ends_the_program_and_what_it_started() {
    let r = registry();
    let spec = sh(&r, "sleep 30 & sleep 30");
    let spec = call(&r, "timeout", &[spec, Value::Float(0.2)]);
    let run = call(&r, "start", &[spec]);
    call(&r, "wait", std::slice::from_ref(&run));
    assert_eq!(call(&r, "why", std::slice::from_ref(&run)), text("timeout"));
    let Value::Float(s) = call(&r, "seconds", std::slice::from_ref(&run)) else {
        panic!("seconds")
    };
    assert!(s < 10.0, "{s}");
    call(&r, "free", &[run]);
    let spec = call(&r, "spec", &[text("true")]);
    let e = r
        .call("process", "timeout", &[spec, Value::Float(0.0)])
        .unwrap_err();
    assert_eq!(code(&e), "bad-timeout");
}

#[test]
fn several_run_at_once_and_one_is_stopped() {
    let r = registry();
    let slow = call(&r, "start", &[sh(&r, "sleep 30")]);
    let fast = call(&r, "start", &[sh(&r, "echo fast")]);
    assert_eq!(call(&r, "done", std::slice::from_ref(&slow)), Value::Int(0));
    let both = Value::Array(Array::vector(ArrayData::Int(vec![int(&slow), int(&fast)])).unwrap());
    assert_eq!(call(&r, "any", &[both]), fast);
    assert_eq!(call(&r, "out", std::slice::from_ref(&fast)), text("fast\n"));
    assert_eq!(call(&r, "stop", std::slice::from_ref(&slow)), slow);
    call(&r, "wait", std::slice::from_ref(&slow));
    assert_eq!(
        call(&r, "why", std::slice::from_ref(&slow)),
        text("stopped")
    );
    assert_eq!(call(&r, "done", std::slice::from_ref(&slow)), Value::Int(1));
    call(&r, "free", &[slow]);
    call(&r, "free", &[fast]);
    let none = Value::Array(Array::vector(ArrayData::Int(vec![])).unwrap());
    let e = r.call("process", "any", &[none]).unwrap_err();
    assert_eq!(code(&e), "no-runs");
}

fn int(v: &Value) -> i64 {
    match v {
        Value::Int(n) => *n,
        _ => panic!("not an Int"),
    }
}

#[test]
fn output_beyond_the_bound_is_counted() {
    let r = registry();
    let spec = sh(&r, "printf 0123456789");
    let spec = call(&r, "bound", &[spec, Value::Float(4.0)]);
    let run = call(&r, "start", &[spec]);
    call(&r, "wait", std::slice::from_ref(&run));
    assert_eq!(call(&r, "out", std::slice::from_ref(&run)), text("0123"));
    assert_eq!(call(&r, "cut", std::slice::from_ref(&run)), Value::Int(6));
    call(&r, "free", &[run]);
}

#[test]
fn environment_path_and_temporary_directories() {
    let r = registry();
    assert_eq!(call(&r, "has", &[text("PATH")]), Value::Int(1));
    assert_eq!(call(&r, "has", &[text("PR_NOT_SET_XYZZY")]), Value::Int(0));
    assert_eq!(call(&r, "env", &[text("PR_NOT_SET_XYZZY")]), text(""));
    assert!(matches!(call(&r, "env", &[text("PATH")]), Value::Text(p) if !p.is_empty()));
    let e = r.call("process", "env", &[text("A=B")]).unwrap_err();
    assert_eq!(code(&e), "bad-name");
    assert!(matches!(call(&r, "which", &[text("sh")]), Value::Text(p) if p.ends_with("/sh")));
    assert_eq!(
        call(&r, "which", &[text("no-such-program-xyzzy")]),
        text("")
    );
    let Value::Text(dir) = call(&r, "temp", &[text("pr-test")]) else {
        panic!("temp")
    };
    assert!(std::path::Path::new(&dir).is_dir(), "{dir}");
    std::fs::write(format!("{dir}/f"), "x").unwrap();
    assert_eq!(call(&r, "clear", &[text(&dir)]), Value::Int(1));
    assert!(!std::path::Path::new(&dir).exists());
    let e = r.call("process", "clear", &[text(&dir)]).unwrap_err();
    assert_eq!(code(&e), "not-temp");
    let e = r
        .call("process", "clear", &[text("/no/such/pr-temp-dir")])
        .unwrap_err();
    assert_eq!(code(&e), "not-temp");
    let e = r.call("process", "temp", &[text("../x")]).unwrap_err();
    assert_eq!(code(&e), "bad-prefix");
}
