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

#[test]
fn local_preview_and_forget() {
    let root = std::env::temp_dir().join(format!("ask-preview-{}", std::process::id()));
    let docs = root.join("Documents/resume");
    fs::create_dir_all(&docs).unwrap();
    fs::write(docs.join("resume.txt"), "Old content").unwrap();
    fs::File::open(docs.join("resume.txt"))
        .unwrap()
        .set_modified(std::time::UNIX_EPOCH)
        .unwrap();
    fs::write(docs.join("CV.md"), "Sample engineer builds Rust tools.").unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_ask"))
        .args(["chat", "--model", "auto"])
        .env("HOME", &root)
        .env("PATH", "")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(
            b"find my resume\nopen the latest one\nsummarize it\n/clear\nsummarize it\n/exit\n",
        )
        .unwrap();
    let out = child.wait_with_output().unwrap();
    fs::remove_dir_all(root).unwrap();
    let log = String::from_utf8(out.stdout).unwrap();
    assert!(
        out.status.success()
            && log.contains("Which search")
            && log.contains("Source excerpts")
            && !log.contains("Old content"),
        "{log}"
    );
    assert_eq!(log.matches("Sample engineer").count(), 2, "{log}");
}
#[test]
fn direct_resume_is_local_and_rejects_tied_times() {
    let root = std::env::temp_dir().join(format!("ask-direct-{}", std::process::id()));
    let docs = root.join("Documents");
    fs::create_dir_all(&docs).unwrap();
    let run = || {
        let out = Command::new(env!("CARGO_BIN_EXE_ask"))
            .env("HOME", &root)
            .env("PATH", "")
            .arg("open my latest resume")
            .output()
            .unwrap();
        assert!(out.status.success());
        String::from_utf8(out.stdout).unwrap()
    };
    for file in ["resume.txt", "CV.md"] {
        let p = docs.join(file);
        fs::write(&p, "Synthetic text").unwrap();
        fs::File::open(p)
            .unwrap()
            .set_modified(std::time::UNIX_EPOCH)
            .unwrap();
        if file == "resume.txt" {
            assert!(run().contains("Synthetic text"))
        }
    }
    let tied = run();
    assert!(
        !tied.contains("Synthetic text") && tied.contains("unique latest"),
        "{tied}"
    );
    fs::remove_dir_all(root).unwrap();
}
