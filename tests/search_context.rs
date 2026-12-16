use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
};
#[test]
fn search_scope_and_clear() {
    let root = std::env::temp_dir().join(format!("ask-search-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for d in ["Downloads", "Documents"] {
        fs::create_dir(root.join(d)).unwrap();
    }
    for name in [
        "Downloads/CV.pdf",
        "Downloads/résumé.txt",
        "Downloads/resume.txt.bak",
        "Downloads/.resume",
        "Documents/CV.doc",
    ] {
        fs::write(root.join(name), "NEVER_READ").unwrap();
    }
    std::os::unix::fs::symlink(
        root.join("Documents/CV.doc"),
        root.join("Downloads/cv-link"),
    )
    .unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_ask"))
        .arg("chat")
        .env("HOME", &root)
        .env("PATH", "")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"find resume in Downloads\nshow the second one\ntry CV instead\nsearch Documents too\n/clear\nshow the second one\n/exit\n").unwrap();
    let out = child.wait_with_output().unwrap();
    let log = String::from_utf8(out.stdout).unwrap();
    assert!(
        log.contains("1. résumé.txt\n2. CV.pdf\n3. resume.txt.bak"),
        "{log}"
    );
    assert_eq!(log.matches("Result 2").count(), 1);
    assert_eq!(log.matches("CV.doc").count(), 1);
    assert!(!log.contains("NEVER_READ") && !log.contains("cv-link") && !log.contains(".resume"));
    fs::remove_dir_all(root).unwrap()
}
