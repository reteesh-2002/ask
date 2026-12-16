use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run_ask(args: &[&str], stdin_data: Option<&str>) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ask"));
    cmd.env("PATH", "")
        .stdin(Stdio::null())
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if stdin_data.is_some() {
        cmd.stdin(Stdio::piped());
    }

    let mut child = cmd.spawn().expect("spawn ask");
    if let Some(input) = stdin_data {
        let mut stdin = child.stdin.take().expect("piped stdin");
        stdin.write_all(input.as_bytes()).expect("write stdin");
    }
    child.wait_with_output().expect("wait ask")
}

fn assert_local_json(out: &Output) {
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let trimmed = stdout.trim();
    assert!(
        trimmed.starts_with('{') && trimmed.ends_with('}'),
        "expected JSON: {trimmed}"
    );
    assert!(trimmed.contains("local"), "expected local mode: {trimmed}");
}

#[test]
fn preview_missing_file_is_local_json_without_read() {
    let out = run_ask(&["--preview", "summarize", "@missing.txt"], None);
    assert_local_json(&out);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        !stdout.contains("No such file"),
        "unexpected file read attempt: {stdout}"
    );
}

#[test]
fn preview_bash_query_is_local_json() {
    let out = run_ask(&["--preview", "is", "bash", "installed?"], None);
    assert_local_json(&out);
}

#[test]
fn chat_invalid_package_keeps_requests_zero() {
    let out = run_ask(&["chat"], Some("/package -oops\n/stats\n/exit\n"));
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let req_line = stdout
        .lines()
        .find(|line| line.contains("Requests"))
        .expect("missing Requests line in /stats");
    assert!(
        req_line.contains("Requests 0"),
        "expected 0 requests, got: {req_line}"
    );
}

#[test]
fn ask_026_f_chat_followup_and_clear() {
    let input = concat!(
        "is git installed\n",
        "is firefixx installed\n",
        "is anydesk installed\n",
        "is mindustry\n",
        "is it installed\n",
        "it is there check\n",
        "/clear\n",
        "is it installed\n",
        "/stats\n",
        "/exit\n",
    );
    let out = run_ask(&["chat"], Some(input));
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Requests 0"), "{stdout}");
    assert_eq!(stdout.matches("Which package").count(), 1, "{stdout}");
}
