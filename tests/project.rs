use std::{
    fs,
    io::Write,
    os::unix::fs::{PermissionsExt, symlink},
    process::{Command, Stdio},
};
#[test]
fn confirmed_new_folder_only() {
    let home = std::env::temp_dir().join(format!("ask-project-{}", std::process::id()));
    fs::create_dir(&home).unwrap();
    let downloads = home.join("Downloads");
    fs::create_dir(&downloads).unwrap();
    let curl = home.join("curl");
    fs::write(
        &curl,
        r#"#!/bin/sh
case "$*" in
*tags*) echo '{"models":[{"name":"fixture"}]}' ;;
*) /usr/bin/cat > request
if [ -f stub ];then echo '{"response":"import os","done":true}';else
echo '{"response":"<html><body>Demo</body></html>","done":true}'
fi ;;
esac"#,
    )
    .unwrap();
    fs::set_permissions(&curl, fs::Permissions::from_mode(0o700)).unwrap();
    let run = |tty: bool, reply: &str| {
        let mut cmd = if tty {
            let mut c = Command::new("/usr/bin/script");
            c.args(["-qec", "exec \"$ASK_BIN\" chat", "/dev/null"]);
            c
        } else {
            let mut c = Command::new(env!("CARGO_BIN_EXE_ask"));
            c.arg("chat");
            c
        };
        let mut child = cmd
            .current_dir(&home)
            .env("HOME", &home)
            .env("ASK_BIN", env!("CARGO_BIN_EXE_ask"))
            .env("ASK_MODEL", "fixture")
            .env("PATH", &home)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        writeln!(
            child.stdin.take().unwrap(),
            "/project unique-folder build a demo page\n{reply}\n/exit"
        )
        .unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success());
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let folder = downloads.join("unique-folder");
    assert!(run(false, "yes").contains("No project save is pending."));
    assert!(!folder.exists());
    assert!(
        !fs::read_to_string(home.join("request"))
            .unwrap()
            .contains("unique-folder")
    );
    assert!(run(true, "n").contains("Cancelled."));
    assert!(!folder.exists());
    fs::write(home.join("stub"), "").unwrap();
    assert!(run(true, "yes").contains("Expected complete"));
    assert!(!folder.exists());
    fs::remove_file(home.join("stub")).unwrap();
    symlink(&home, &folder).unwrap();
    assert!(run(true, "yes").contains("already exists"));
    fs::remove_file(&folder).unwrap();
    assert!(run(true, "yes").contains("Saved "));
    let file = folder.join("index.html");
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "<html><body>Demo</body></html>\n"
    );
    fs::write(&file, "USER").unwrap();
    assert!(run(true, "yes").contains("already exists"));
    assert_eq!(fs::read_to_string(&file).unwrap(), "USER");
    fs::remove_dir_all(home).unwrap();
}
