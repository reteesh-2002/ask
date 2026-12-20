#[path = "../src/sanitize.rs"]
mod sanitize;
use sanitize::clean;
#[allow(dead_code)]
#[path = "../src/actions.rs"]
mod actions;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let path = std::env::temp_dir().join(format!(
            "ask46b-{label}-{}-{stamp}-{id}",
            std::process::id()
        ));
        fs::create_dir(&path).expect("create temp dir");
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn setup(label: &str) -> (TempDir, PathBuf) {
    let root = TempDir::new(label);
    let downloads = root.path().join("downloads");
    fs::create_dir(&downloads).expect("create downloads dir");
    (root, downloads)
}

#[test]
fn approve_within_window_succeeds() {
    let (_root, downloads) = setup("approve");
    let now = Instant::now();
    let mut pending = actions::Pending::new(&downloads, "Sample", now).expect("create pending");
    assert!(
        pending
            .resolve(true, now + Duration::from_millis(29_999))
            .is_ok()
    );
}

#[test]
fn denial_returns_err() {
    let (_root, downloads) = setup("deny");
    let now = Instant::now();
    let mut pending = actions::Pending::new(&downloads, "Sample", now).expect("create pending");
    assert!(pending.resolve(false, now).is_err());
    assert!(!downloads.join("Sample").exists());
}

#[test]
fn replay_after_approval_returns_err() {
    let (_root, downloads) = setup("replay-approve");
    let now = Instant::now();
    let mut pending = actions::Pending::new(&downloads, "Sample", now).expect("create pending");
    assert!(pending.resolve(true, now).is_ok());
    assert!(pending.resolve(true, now).is_err());
}

#[test]
fn replay_after_denial_returns_err() {
    let (_root, downloads) = setup("replay-deny");
    let now = Instant::now();
    let mut pending = actions::Pending::new(&downloads, "Sample", now).expect("create pending");
    assert!(pending.resolve(false, now).is_err());
    assert!(pending.resolve(true, now).is_err());
}

#[test]
fn expiry_at_or_after_30s_returns_err() {
    let (_root, downloads) = setup("expiry");
    for elapsed in [Duration::from_secs(30), Duration::from_secs(31)] {
        let now = Instant::now();
        let mut pending = actions::Pending::new(&downloads, "Sample", now).expect("create pending");
        assert!(pending.resolve(true, now + elapsed).is_err());
        assert!(!downloads.join("Sample").exists());
    }
}

#[test]
fn target_exists_before_resolve_returns_err() {
    let (_root, downloads) = setup("target-before-resolve");
    let target = downloads.join("Sample");
    let now = Instant::now();
    let mut pending = actions::Pending::new(&downloads, "Sample", now).expect("create pending");
    fs::write(&target, b"keep").expect("write existing target");
    assert!(pending.resolve(true, now).is_err());
    assert_eq!(fs::read(&target).expect("read existing target"), b"keep");
}

#[test]
fn target_exists_before_new_returns_err() {
    let (_root, downloads) = setup("target-before-new");
    let target = downloads.join("Sample");
    fs::write(&target, b"keep").expect("write existing target");
    let now = Instant::now();
    let result = actions::Pending::new(&downloads, "Sample", now)
        .and_then(|mut pending| pending.resolve(true, now));
    assert!(result.is_err());
    assert_eq!(fs::read(&target).expect("read existing target"), b"keep");
}

#[test]
fn parent_replaced_returns_err() {
    let (root, downloads) = setup("parent-replaced");
    let moved = root.path().join("moved");
    let now = Instant::now();
    let mut pending = actions::Pending::new(&downloads, "Sample", now).expect("create pending");
    fs::rename(&downloads, &moved).expect("rename original downloads");
    fs::create_dir(&downloads).expect("recreate downloads dir");
    assert!(pending.resolve(true, now).is_err());
}

#[test]
fn parent_removed_returns_err() {
    let (root, downloads) = setup("parent-removed");
    let moved = root.path().join("moved");
    let now = Instant::now();
    let mut pending = actions::Pending::new(&downloads, "Sample", now).expect("create pending");
    fs::rename(&downloads, &moved).expect("rename downloads dir");
    assert!(pending.resolve(true, now).is_err());
}

#[cfg(unix)]
#[test]
fn parent_symlink_swap_returns_err() {
    let (root, downloads) = setup("parent-symlink");
    let moved = root.path().join("moved");
    let decoy = root.path().join("decoy");
    fs::create_dir(&decoy).expect("create decoy dir");
    let now = Instant::now();
    let mut pending = actions::Pending::new(&downloads, "Sample", now).expect("create pending");
    fs::rename(&downloads, &moved).expect("rename original downloads");
    std::os::unix::fs::symlink(&decoy, &downloads).expect("symlink decoy downloads");
    assert!(pending.resolve(true, now).is_err());
}

#[test]
fn terminal_only_approval_and_preview() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let home = TempDir::new("tty");
    let downloads = home.path().join("Downloads");
    fs::create_dir(&downloads).unwrap();
    let bin = env!("CARGO_BIN_EXE_ask");
    let q = "create a folder named Projects in Downloads";
    let out = Command::new(bin)
        .env("HOME", home.path())
        .args(["--preview", q])
        .output()
        .unwrap();
    assert!(out.status.success() && String::from_utf8_lossy(&out.stdout).contains("Projects"));
    assert!(!downloads.join("Projects").exists());
    for (tty, approval) in [(false, "y"), (true, "n"), (true, "y")] {
        let mut command = if tty {
            let mut script = Command::new("/usr/bin/script");
            script.args(["-qec", "exec \"$ASK_BIN\" chat", "/dev/null"]);
            script
        } else {
            let mut cmd = Command::new(bin);
            cmd.arg("chat");
            cmd
        };
        let mut child = command
            .env("HOME", home.path())
            .env("ASK_BIN", bin)
            .env("PATH", "")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        writeln!(child.stdin.take().unwrap(), "{q}\n{approval}\n/exit").unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success(), "{output:?}");
        assert_eq!(
            downloads.join("Projects").exists(),
            tty && approval == "y",
            "{output:?}"
        );
    }
    assert_eq!(fs::read_dir(downloads.join("Projects")).unwrap().count(), 0);
}
