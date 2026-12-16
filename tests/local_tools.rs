use std::io::Write;
use std::process::{Command, Stdio};

fn ask_cmd() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ask"));
    cmd.env("PATH", "");
    cmd
}

#[test]
fn preview_open_and_find_contain_local_json() {
    for prompt in ["open example", "find notes"] {
        let out = ask_cmd()
            .args(["--preview", prompt])
            .output()
            .expect("run ask --preview");
        assert!(out.status.success(), "preview failed for {prompt}");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            stdout.contains('{') && stdout.contains("\"local\""),
            "expected local JSON in stdout: {stdout}"
        );
    }
}

#[test]
fn chat_open_nonexistent_never_launches() {
    let mut child = ask_cmd()
        .arg("chat")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn ask chat");

    child
        .stdin
        .take()
        .expect("piped stdin")
        .write_all(b"/open nonexistent-example\ny\n/stats\n/exit\n")
        .expect("write chat commands");

    let out = child.wait_with_output().expect("wait for ask");
    assert!(out.status.success(), "chat exited with {:?}", out.status);
    let combined = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
    .to_ascii_lowercase();
    assert!(
        combined.contains("no matching") && combined.contains("requests 0"),
        "{combined}"
    );
    assert!(
        !combined.contains("launch requested"),
        "unexpected launch: {combined}"
    );
    assert!(
        !combined.contains("panicked"),
        "unexpected panic: {combined}"
    );
}
#[test]
fn piped_approval_cannot_open_a_discovered_app() {
    let root = std::env::temp_dir().join(format!("ask-home-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let dir = root.join(".local/share/applications");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("ask-fixture.desktop"),
        "[Desktop Entry]\nName=Ask Fixture\nType=Application\nExec=/usr/bin/false\n",
    )
    .unwrap();
    let mut child = ask_cmd()
        .arg("chat")
        .env("HOME", &root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"/app Ask Fixture\nopen it\ny\n/stats\n/exit\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    let log = String::from_utf8(out.stdout).unwrap();
    assert!(
        log.contains("Preview only")
            && log.contains("Requests 0")
            && log.contains("Piped replies")
            && !log.contains("Launch requested"),
        "{log}"
    );
    std::fs::remove_dir_all(root).unwrap();
}
