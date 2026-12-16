use std::io::Write;
use std::process::{Command, Output, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_ask");

fn run_ask(args: &[&str], stdin_data: Option<&str>) -> Output {
    let mut cmd = Command::new(BIN);
    cmd.args(args)
        .env("PATH", "")
        .env_remove("ASK_MODEL")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if stdin_data.is_some() {
        cmd.stdin(Stdio::piped());
    } else {
        cmd.stdin(Stdio::null());
    }
    let mut child = cmd.spawn().expect("failed to spawn ask");
    if let Some(input) = stdin_data {
        let mut stdin = child.stdin.take().expect("failed to open stdin");
        stdin
            .write_all(input.as_bytes())
            .expect("failed to write stdin");
    }
    child.wait_with_output().expect("failed to wait for ask")
}

fn assert_ok_stdout(output: &Output) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "expected exit 0, got {:?}\nstdout: {}\nstderr: {}",
        output.status.code(),
        stdout,
        stderr
    );
    stdout
}

#[test]
fn direct_ram_query_reports_ram_without_path() {
    let out = run_ask(&["how much RAM is available?"], None);
    let stdout = assert_ok_stdout(&out);
    assert!(
        stdout.to_ascii_lowercase().contains("ram"),
        "expected RAM in output, got: {stdout}"
    );
}

#[test]
fn chat_slash_commands_succeed_without_ollama() {
    let out = run_ask(&["chat"], Some("/stats\n/model\n/clear\n/exit\n"));
    let stdout = assert_ok_stdout(&out);
    assert!(
        stdout.contains("RAM") && stdout.contains("model"),
        "expected chat output"
    );
}

#[test]
fn preview_direct_ram_shows_local() {
    let out = run_ask(&["--preview", "how much RAM is available?"], None);
    let stdout = assert_ok_stdout(&out);
    assert!(
        stdout.to_ascii_lowercase().contains("local"),
        "expected local in preview output, got: {stdout}"
    );
}

#[test]
fn preview_ram_howto_shows_json_prompt() {
    let out = run_ask(&["--preview", "how do I check RAM"], None);
    let stdout = assert_ok_stdout(&out);
    let lower = stdout.to_ascii_lowercase();
    assert!(
        stdout.contains('{') && stdout.contains('}') && lower.contains("prompt"),
        "expected JSON prompt in preview output, got: {stdout}"
    );
}
#[test]
fn no_implicit_reads() {
    for args in [
        vec!["--preview", "--no-context", "why is my laptop slow?"],
        vec!["--preview", "--explain", "ram"],
    ] {
        let out = run_ask(&args, None);
        assert!(assert_ok_stdout(&out).contains("prompt"));
    }
    assert!(assert_ok_stdout(&run_ask(&["--preview", "ram"], Some("ram"))).contains("prompt"));
    let out = run_ask(&["chat"], Some("hello\nram\n/stats\n/exit\n"));
    let text = assert_ok_stdout(&out);
    assert!(text.contains("failures 1") && text.contains("RAM"));
}
#[test]
fn informal_ram_questions_stay_offline() {
    let questions = [
        "how much ram is now avilable",
        "total ram",
        "i amen total full ram",
        "How much memory is currently available?",
        "what's my total RAM?",
    ];
    for q in questions {
        let preview = assert_ok_stdout(&run_ask(&["--preview", q], None));
        assert_eq!(preview.trim(), r#"{"local":"RAM"}"#);
    }
    let chat = format!("{}\n/stats\n/exit\n", questions.join("\n"));
    let out = assert_ok_stdout(&run_ask(&["chat", "--model", "auto"], Some(&chat)));
    assert!(out.contains("Requests 0"), "{out}");
    assert_eq!(out.matches("GiB total").count(), questions.len() + 1);
    for q in [
        "how do I check total RAM?",
        "how much RAM do I need for gaming?",
        "explain available RAM",
    ] {
        assert!(assert_ok_stdout(&run_ask(&["--preview", q], None)).contains("prompt"));
    }
}
