use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const SLOW_QUERY: &str = "why is my laptop slow?";

struct TempHome(PathBuf);

impl TempHome {
    fn new(label: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let base = std::env::temp_dir();
        let pid = std::process::id();
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();

        for _ in 0..64 {
            let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = base.join(format!("ask-{label}-{pid}-{nanos}-{seq}"));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(err) => panic!("failed to create synthetic HOME {}: {err}", path.display()),
            }
        }
        panic!("failed to create unique synthetic HOME for {label}");
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempHome {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn base_cmd(home: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ask"));
    cmd.env_clear()
        .env("PATH", "")
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join(".config"))
        .env("XDG_DATA_HOME", home.join(".local/share"))
        .env("XDG_STATE_HOME", home.join(".local/state"))
        .env("XDG_CACHE_HOME", home.join(".cache"))
        .env("NO_COLOR", "1")
        .current_dir(home);
    cmd
}

fn run_args(home: &Path, args: &[&str]) -> Output {
    base_cmd(home)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("failed to run ask")
}

fn run_chat(home: &Path, lines: &[&str]) -> Output {
    let mut child = base_cmd(home)
        .arg("chat")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to spawn ask chat");

    let mut stdin = child.stdin.take().expect("failed to open stdin");
    for line in lines {
        writeln!(stdin, "{line}").expect("failed to write chat input");
    }
    stdin.flush().expect("failed to flush chat input");
    drop(stdin);

    child
        .wait_with_output()
        .expect("failed to wait on ask chat")
}

fn assert_success(context: &str, output: &Output) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "{context}: expected exit 0, got {:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
        output.status,
    );
    stdout
}

fn assert_has_metrics(context: &str, stdout: &str) {
    let lower = stdout.to_ascii_lowercase();
    assert!(
        lower.contains("cpu"),
        "{context}: missing CPU in output:\n{stdout}"
    );
    assert!(
        lower.contains("ram"),
        "{context}: missing RAM in output:\n{stdout}"
    );
    assert!(
        lower.contains("pressure"),
        "{context}: missing pressure in output:\n{stdout}"
    );
}

#[test]
fn offline_diagnosis() {
    let home = TempHome::new("offline");
    for preview in [true, false] {
        let args = if preview {
            vec!["--preview", SLOW_QUERY]
        } else {
            vec!["--preview", "--no-context", SLOW_QUERY]
        };
        let json: serde_json::Value =
            serde_json::from_str(&assert_success("preview", &run_args(home.path(), &args)))
                .unwrap();
        if preview {
            assert_eq!(json["local"], "slow system")
        } else {
            assert!(json.get("local").is_none())
        }
    }
    let text = assert_success("offline", &run_args(home.path(), &[SLOW_QUERY]));
    assert_has_metrics("offline", &text);
    let text = assert_success(
        "follow-up",
        &run_chat(home.path(), &[SLOW_QUERY, "check again", "/exit"]),
    );
    assert_eq!(text.matches("Measured over").count(), 2, "{text}");
}
