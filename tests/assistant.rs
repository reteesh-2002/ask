// ASK-025-2
use std::io::Write;
use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_ask");

fn run_ask(args: &[&str], input: Option<&str>) -> String {
    let mut cmd = Command::new(BIN);
    cmd.args(args)
        .env("PATH", "")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if input.is_some() {
        cmd.stdin(Stdio::piped());
    } else {
        cmd.stdin(Stdio::null());
    }

    let mut child = cmd.spawn().expect("spawn ask");
    if let Some(data) = input {
        let mut stdin = child.stdin.take().expect("stdin");
        stdin.write_all(data.as_bytes()).expect("write stdin");
    }

    let out = child.wait_with_output().expect("wait ask");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "ask {args:?} failed: {stderr}");
    stdout
}

#[test]
fn chat_flow_clear_and_stats() {
    let input = "ram\nwhat about total?\n/clear\nwhat about total?\n/stats\n/exit\n";
    let out = run_ask(&["chat"], Some(input));

    assert_eq!(out.matches("Which reading").count(), 1);
    assert_eq!(out.matches("GiB total").count(), 3);
    let ram_idx = out.find("RAM").expect("missing RAM output");
    let clarify_idx = out.find("Which reading").expect("missing clarification");
    assert!(
        clarify_idx > ram_idx,
        "expected clarification after RAM and /clear"
    );
    assert!(
        out.lines().any(|line| line.contains("Requests 0")),
        "expected Requests 0 in stats:\n{out}"
    );
}

#[test]
fn direct_preview_local_and_json() {
    for cmd in ["uptime", "network", "processes"] {
        let plain = run_ask(&[cmd], None);
        assert!(!plain.trim().is_empty(), "empty output for {cmd}");

        let json = run_ask(&[cmd, "--preview"], None);
        let trimmed = json.trim();
        assert!(serde_json::from_str::<serde_json::Value>(trimmed).unwrap()["local"].is_string());
        assert!(
            trimmed.starts_with('{') && trimmed.ends_with('}'),
            "expected JSON object for {cmd}:\n{trimmed}"
        );
    }
}
#[test]
fn local_measure_and_general_questions() {
    let out = run_ask(
        &["chat"],
        Some(
            "/measure how many bytes have been received and sent?\nagain\nshow my batteyr level\nmemroy usge\n/stats\n/exit\n",
        ),
    );
    assert_eq!(out.matches("Network counters").count(), 3);
    assert!(
        out.contains("Requests 0")
            && out.matches("Battery").count() == 2
            && out.matches("RAM").count() == 2
    );
    for text in [
        "what is memory?",
        "how do I check network usage?",
        "write a script to show processes",
    ] {
        assert!(run_ask(&["--preview", text], None).contains("prompt"));
    }
}
