// Run against an extracted, trusted ASK package, never the user's home.
use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
};
fn main() {
    let root = fs::canonicalize(
        std::env::args_os()
            .nth(1)
            .expect("provide extracted package root"),
    )
    .unwrap();
    assert_ne!(root, std::path::Path::new("/"));
    let bin = root.join("usr/bin/ask");
    assert_eq!(bin.canonicalize().unwrap(), root.join("usr/lib/ask/ask"));
    let home = std::env::temp_dir().join(format!("ask-staged-{}", std::process::id()));
    fs::create_dir(&home).unwrap();
    let run = |args: &[&str], input: &str, success: bool| {
        let mut child = Command::new(&bin)
            .args(args)
            .current_dir(&home)
            .env_clear()
            .env("HOME", &home)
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
            .write_all(input.as_bytes())
            .unwrap();
        let o = child.wait_with_output().unwrap();
        assert_eq!(o.status.success(), success, "{args:?} {o:?}");
        assert!(o.status.code().is_some_and(|v| v <= 2));
        String::from_utf8(o.stdout).unwrap()
    };
    let caps: serde_json::Value = serde_json::from_str(&run(&["capabilities"], "", true)).unwrap();
    assert_eq!(caps["desktop_sibling"], true);
    assert_eq!(caps["specialist_sibling"], true);
    assert_eq!(caps["ollama_on_path"], false);
    assert_eq!(
        run(&["--selection", "unique lines"], "one\ntwo\none", true),
        "one\ntwo\n"
    );
    assert!(run(&["--selection", "format json"], "{", false).is_empty());
    let file = home.join("Release notes.md");
    let original = "Plan\nDeployment on Tuesday.";
    fs::write(&file, original).unwrap();
    let path = file.to_str().unwrap();
    assert_eq!(
        run(&["--selection", "related in files: rollout"], path, true).trim(),
        "Release notes.md:2 · Deployment on Tuesday."
    );
    assert!(
        run(&["--selection", "find in this file: rollout"], path, true).contains("No matching")
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), original);
    fs::remove_file(&file).unwrap();
    assert!(run(&["--selection", "summarize this file"], path, false).is_empty());
    fs::remove_dir(home).unwrap();
    for entry in ["ask", "ask-files"] {
        let f = root.join(format!("usr/share/applications/{entry}.desktop"));
        assert!(
            Command::new("desktop-file-validate")
                .arg(f)
                .status()
                .unwrap()
                .success()
        );
    }
    println!(
        "Staged checks passed · companion discovery, offline transformations, rejection, source citations, deletion, launchers"
    );
}
