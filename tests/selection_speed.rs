use std::{
    io::Write,
    process::{Command, Stdio},
};
fn ask(mode: &str, action: &str, preview: bool) -> String {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ask"));
    cmd.args(["--selection", "--speed", mode, "--model", "auto"]);
    if preview {
        cmd.arg("--preview");
    }
    let mut child = cmd
        .arg(action)
        .env("PATH", "")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    for i in 0..600 {
        writeln!(input, "This finding {i} should be checked by an engineer.").unwrap();
    }
    writeln!(input, "The orchid timeout is 180 seconds.").unwrap();
    drop(input);
    let r = child.wait_with_output().unwrap();
    assert!(r.status.success());
    String::from_utf8(r.stdout).unwrap()
}
#[test]
fn speed_modes() {
    let plan =
        |mode, action| serde_json::from_str::<serde_json::Value>(&ask(mode, action, true)).unwrap();
    let quick = plan("balanced", "Summarize");
    assert_eq!(quick["parts"], 6);
    assert!(quick["source_bytes"].as_u64() < quick["bytes"].as_u64());
    for (mode, action) in [
        ("deep", "Summarize"),
        ("balanced", "Rewrite"),
        ("balanced", "Translate to Hindi"),
        ("balanced", "Format as Markdown"),
    ] {
        let full = plan(mode, action);
        assert_eq!(full["source_bytes"], full["bytes"]);
    }
    assert!(ask("instant", "What is the orchid timeout?", false).contains("180 seconds"));
}

#[test]
fn hidden_tools_follow_selected_text_requests() {
    for (request, tool) in [
        ("Can you please fix the grammar?", "grammar"),
        ("translate this from Hindi to English", "hi-en"),
        ("English to Hindi", "en-hi"),
    ] {
        let plan: serde_json::Value =
            serde_json::from_str(&ask("balanced", request, true)).unwrap();
        assert_eq!(plan["specialist"], tool);
        assert_eq!(plan["ollama"], false);
    }
    for (request, base) in [
        ("Please rewrite this.", "Rewrite"),
        ("Translate this into Hindi", "Translate to Hindi"),
        ("summarize this", "Summarize"),
    ] {
        assert_eq!(ask("balanced", request, true), ask("balanced", base, true));
    }
    assert!(!ask("deep", "What does fix grammar mean?", true).contains("specialist"));
}
