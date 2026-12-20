use std::{
    io::Write,
    process::{Command, Stdio},
};
#[test]
fn web_requires_opt_in_and_terminal_consent() {
    for (enabled, tty, expected) in [
        (false, false, "Web disabled"),
        (true, false, "interactive consent"),
        (true, true, "Cancelled."),
    ] {
        let mut cmd = if tty {
            let mut cmd = Command::new("/usr/bin/script");
            cmd.args(["-qec", "exec \"$ASK_BIN\" chat", "/dev/null"]);
            cmd
        } else {
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_ask"));
            cmd.arg("chat");
            cmd
        };
        let mut child = cmd
            .env("SHELL", "/bin/sh")
            .env("ASK_BIN", env!("CARGO_BIN_EXE_ask"))
            .env("ASK_WEB", if enabled { "1" } else { "0" })
            .env("PATH", "")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let reply = if tty { "n\n" } else { "" };
        writeln!(
            child.stdin.take().unwrap(),
            "/web https://example.invalid/ test\n{reply}/exit"
        )
        .unwrap();
        let out = child.wait_with_output().unwrap();
        let log = String::from_utf8_lossy(&out.stdout).to_string()
            + &String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success() && log.contains(expected), "{log}");
    }
}
