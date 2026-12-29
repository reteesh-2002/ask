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

#[test]
fn ordinary_resume_wording_returns_the_same_candidates_offline() {
    let root = std::env::temp_dir().join(format!("ask-wording-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::create_dir(root.join("Documents")).unwrap();
    fs::create_dir(root.join("Downloads")).unwrap();
    let names = ["Cloud Resume.txt", "Python Resume.txt", "Python CV.txt"];
    for name in names.into_iter().chain(["Meeting notes.txt"]) {
        fs::write(root.join("Documents").join(name), "NEVER_READ").unwrap();
    }
    let ask = |q: &str| {
        let o = Command::new(env!("CARGO_BIN_EXE_ask"))
            .env_clear()
            .env("HOME", &root)
            .env("PATH", "")
            .current_dir(&root)
            .arg(q)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        (
            o.status.success(),
            String::from_utf8(o.stdout).unwrap() + &String::from_utf8_lossy(&o.stderr),
        )
    };
    for q in [
        "find resume in Documents",
        "find resumes in Documents",
        "Find my resumes in Documents",
        "find my resume",
        "find my CV",
        "find my résumé",
        "find my resuem",
        "show me my resumes",
        "where is my resume?",
        "could you find my resume in Documents?",
        "search Documents for my resume",
        "Documents mein mera resume dhundo",
    ] {
        let (ok, out) = ask(q);
        assert!(
            ok && names.iter().all(|n| out.contains(n))
                && !out.contains("Meeting notes")
                && !out.contains("NEVER_READ"),
            "{q} {out}"
        );
    }
    let (_, empty) = ask("find my CV in Downloads");
    assert!(
        empty.contains("search Documents too") && !empty.contains("search Downloads too"),
        "{empty}"
    );
    assert!(ask("find my CV in Desktop").1.contains("Folder not found"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn open_number_uses_display_order_and_forgets_after_clear() {
    let root = std::env::temp_dir().join(format!("ask-numbered-{}", std::process::id()));
    let docs = root.join("Documents/resume");
    fs::create_dir_all(&docs).unwrap();
    for i in 1..=7 {
        let file = docs.join(format!("resume-{i}.txt"));
        fs::write(&file, format!("Synthetic document {i}.")).unwrap();
        fs::File::open(file)
            .unwrap()
            .set_modified(std::time::UNIX_EPOCH)
            .unwrap();
    }
    let mut child = Command::new(env!("CARGO_BIN_EXE_ask"))
        .arg("chat")
        .env("HOME", &root)
        .env("PATH", "")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"find my resume\nopen number 9\nopen number 8\nopen number 7\nsummarize it\nopen #2\n/clear\nopen number 7\n/exit\n").unwrap();
    let out = child.wait_with_output().unwrap();
    let log = String::from_utf8(out.stdout).unwrap();
    assert!(
        out.status.success()
            && log.contains("No such search result")
            && log.contains("is a folder")
            && log.contains("Which search"),
        "{log}"
    );
    assert_eq!(log.matches("Synthetic document 7.").count(), 2, "{log}");
    assert_eq!(log.matches("Synthetic document 2.").count(), 1, "{log}");
    assert!(!log.contains("desktop application"));
    fs::remove_dir_all(root).unwrap();
}
