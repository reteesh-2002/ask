use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
};
#[test]
fn inspect_path_without_inference() {
    let root = std::env::temp_dir().join(format!("ask-path-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let inspect = |name: &str, preview: bool, q: &str| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ask"));
        if preview {
            cmd.arg("--preview");
        }
        let mut child = cmd
            .env("HOME", &root)
            .env("PATH", "")
            .args([
                "--private",
                "--model",
                "auto",
                "--no-context",
                "--selection",
                "--speed",
                "balanced",
                "--",
                q,
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        writeln!(child.stdin.take().unwrap(), "{}", root.join(name).display()).unwrap();
        child.wait_with_output().unwrap()
    };
    let run = |name: &str, preview: bool| inspect(name, preview, "what is in that file path");
    fs::write(
        root.join("notes.md"),
        "Schedule\nDeployment on Tuesday.\nTesting follows.",
    )
    .unwrap();
    let matches = inspect("notes.md", false, "find in this file: deployment");
    assert_eq!(
        String::from_utf8_lossy(&matches.stdout).trim(),
        "notes.md:2 · Deployment on Tuesday."
    );
    fs::write(root.join("my notes.md"), "Schedule\nDeployment on Tuesday.").unwrap();
    for (q, found) in [
        ("find in this file: rollout", false),
        ("related in files: rollout", true),
        ("find in this file: rollout", false),
    ] {
        let o = inspect("my notes.md", false, q);
        assert!(o.status.success());
        assert_eq!(
            String::from_utf8_lossy(&o.stdout).contains("my notes.md:2"),
            found
        );
    }
    let f = root.join("BOARD.html");
    assert!(run("BOARD.html", true).status.success());
    fs::write(&f,"<title>Test page</title><style>PRIVATE_STYLE</style><h1>First heading</h1><script src=\"test.js\">PRIVATE_SCRIPT</script>").unwrap();
    let output = run("BOARD.html", false);
    let out = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success()
            && out.contains("Test page")
            && out.contains("First heading")
            && out.contains("test.js")
            && !out.contains("PRIVATE"),
        "{output:?}"
    );
    fs::write(&f, "<title>Updated</title>").unwrap();
    assert!(String::from_utf8_lossy(&run("BOARD.html", false).stdout).contains("Updated"));
    std::os::unix::fs::symlink(&f, root.join("link.html")).unwrap();
    for path in [
        "link.html",
        "../BOARD.html",
        ".private.txt",
        "missing.md",
        "unknown.bin",
    ] {
        assert!(!run(path, false).status.success())
    }
    fs::remove_dir_all(root).unwrap()
}
#[test]
fn multi_file_citations() {
    let root = std::env::temp_dir().join(format!("ask-multi-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let mut paths = String::new();
    for name in ["log.md", "notes.txt"] {
        let p = root.join(name);
        fs::write(&p, "Intro\nRelease on Monday.").unwrap();
        paths.push_str(&format!("{}\n", p.display()));
    }
    for q in [
        "find in these files: release",
        "summarize files",
        "unsupported prompt",
    ] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_ask"))
            .args(["--selection", "--", q])
            .env("ASK_FILE_SELECTION", "1")
            .env("HOME", &root)
            .env("PATH", "")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(paths.as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        if q.starts_with("unsupported") {
            assert!(!out.status.success());
            continue;
        }
        let s = String::from_utf8_lossy(&out.stdout);
        assert!(
            s.contains("log.md:2") && s.contains("notes.txt:2"),
            "{out:?}"
        );
    }
    fs::remove_dir_all(root).unwrap()
}
