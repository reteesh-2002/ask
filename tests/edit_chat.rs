use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn ask_029_f_edit_chat() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_ask"))
        .arg("chat")
        .env("PATH", "")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn ask");

    let script = concat!(
        "edit example.html\n",
        "/edit @example.html\n",
        "what do you mean\n",
        "just edit example.html css\n",
        "/edit @example.html\n",
        "/cancel\n",
        "/stats\n",
        "/exit\n",
    );
    child
        .stdin
        .take()
        .expect("piped stdin")
        .write_all(script.as_bytes())
        .expect("write stdin");

    let out = child.wait_with_output().expect("wait for ask");
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("/edit @example.html"), "stdout: {stdout}");
    assert!(
        stdout.matches("/edit @example.html css").count() >= 2,
        "stdout: {stdout}"
    );
    assert!(stdout.contains("Requests 0"), "stdout: {stdout}");
}
