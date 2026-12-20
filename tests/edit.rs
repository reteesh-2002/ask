use std::{
    fs,
    io::Write,
    os::unix::fs::{PermissionsExt, symlink},
    process::{Command, Stdio},
};
#[test]
fn edit_confirmation() {
    let dir = std::env::temp_dir().join(format!("ask-edit-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let fake = dir.join("curl");
    fs::write(
        &fake,
        r#"#!/bin/sh
case "$*" in
 *tags*) echo '{"models":[{"name":"fixture"}]}' ;;
 *) /usr/bin/cat > request
 if [ -f truncated ]; then echo '{"response":"partial","done":true,"done_reason":"length"}'; exit 0; fi
 if [ -f noop ]; then printf '%s\n' '{"response":"{\"changes\":[{\"selector\":\"body\",\"property\":\"color\",\"old\":\"red\",\"new\":\"red\"}]}","done":true}'; exit 0; fi
 if [ "$STALE" = yes ]; then echo "outside edit" > page.html; fi
 printf '%s\n' '{"response":"{\"changes\":[{\"selector\":\"body\",\"property\":\"color\",\"old\":\"red\",\"new\":\"blue\"}]}","done":true}' ;;
esac"#,
    )
    .unwrap();
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o700)).unwrap();
    let file = dir.join("page.html");
    let backup = dir.join("page.html.ask-backup");
    let original = "<style>\r\nbody { color: red; }\r\n</style><script>private</script>";
    fs::write(&file, original).unwrap();
    symlink("page.html", dir.join("link.html")).unwrap();
    let run = |name: &str, reply: &str, stale: bool, tty: bool| {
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
            .current_dir(&dir)
            .env("SHELL", "/bin/sh")
            .env("ASK_BIN", env!("CARGO_BIN_EXE_ask"))
            .env("XDG_CONFIG_HOME", &dir)
            .env("PATH", &dir)
            .env("ASK_MODEL", "fixture")
            .env("STALE", if stale { "yes" } else { "no" })
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        writeln!(
            child.stdin.take().unwrap(),
            "/edit @{name} make blue\n{reply}\n/exit"
        )
        .unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success());
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    assert!(run("link.html", "", false, true).contains("Links refused"));
    assert!(!dir.join("request").exists());
    run("page.html", "", false, false);
    assert_eq!(fs::read_to_string(&file).unwrap(), original);
    assert!(
        !fs::read_to_string(dir.join("request"))
            .unwrap()
            .contains("private")
    );
    assert!(run("page.html", "n", false, true).contains("Discarded"));
    fs::write(dir.join("truncated"), "").unwrap();
    assert!(run("page.html", "y", false, true).contains("Token limit reached"));
    assert_eq!(fs::read_to_string(&file).unwrap(), original);
    fs::remove_file(dir.join("truncated")).unwrap();
    fs::write(dir.join("noop"), "").unwrap();
    let noop = run("page.html", "", false, true);
    assert!(noop.contains("No CSS declarations changed"), "{noop}");
    assert!(!noop.contains("Apply to"));
    assert_eq!(fs::read_to_string(&file).unwrap(), original);
    fs::remove_file(dir.join("noop")).unwrap();
    assert!(run("page.html", "y", true, true).contains("File changed"));
    assert_eq!(fs::read_to_string(&file).unwrap(), "outside edit\n");
    fs::write(&file, original).unwrap();
    let log = run("page.html", "y", false, true);
    assert!(log.contains("Updated page.html"), "{log}");
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        original.replace("red", "blue")
    );
    assert!(!backup.exists());
    assert!(log.contains("Apply to page.html? [y/N]"));
    fs::write(&file, original).unwrap();
    let log = run("page.html", "y\n/undo\nn\n/undo\ny\n/undo", false, true);
    assert!(
        log.contains("Restored page.html") && log.contains("No edit to undo"),
        "{log}"
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), original);
    let log = run("page.html", "y\n/clear\n/undo", false, true);
    assert!(log.contains("No edit to undo"), "{log}");
    assert!(!backup.exists());
    fs::write(&file, original).unwrap();
    fs::write(&backup, "existing").unwrap();
    fs::write(&file, original).unwrap();
    assert!(run("page.html", "y", false, true).contains("Updated page.html"));
    assert_eq!(fs::read_to_string(&backup).unwrap(), "existing");
    for name in [
        "curl",
        "page.html",
        "page.html.ask-backup",
        "request",
        "link.html",
    ] {
        fs::remove_file(dir.join(name)).unwrap();
    }
    fs::remove_dir(dir).unwrap();
}

#[test]
fn intervening_user_edit_survives_undo() {
    use std::io::{BufRead, BufReader};
    let dir = std::env::temp_dir().join(format!("ask-undo-stale-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let fake = dir.join("curl");
    fs::write(&fake,r#"#!/bin/sh
case "$*" in
 *tags*) echo '{"models":[{"name":"fixture"}]}' ;;
 *) /usr/bin/cat >/dev/null
 printf '%s\n' '{"response":"{\"changes\":[{\"selector\":\"body\",\"property\":\"color\",\"old\":\"red\",\"new\":\"blue\"}]}","done":true}' ;;
esac"#).unwrap();
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o700)).unwrap();
    let path = dir.join("page.css");
    fs::write(&path, "body { color: red; }").unwrap();
    let mut child = Command::new("/usr/bin/timeout")
        .args([
            "8",
            "/usr/bin/script",
            "-qec",
            "exec \"$ASK_BIN\" chat",
            "/dev/null",
        ])
        .current_dir(&dir)
        .env("ASK_BIN", env!("CARGO_BIN_EXE_ask"))
        .env("SHELL", "/bin/sh")
        .env("HOME", &dir)
        .env("ASK_MODEL", "fixture")
        .env("PATH", &dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    writeln!(input, "/edit @page.css make blue\ny").unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    assert!(
        lines
            .by_ref()
            .any(|l| l.unwrap().contains("Updated page.css."))
    );
    fs::write(&path, "user change").unwrap();
    writeln!(input, "/undo\n/exit").unwrap();
    drop(input);
    let output = lines.collect::<Result<Vec<_>, _>>().unwrap().join("\n");
    assert!(child.wait().unwrap().success());
    assert!(output.contains("Undo refused"), "{output}");
    assert_eq!(fs::read_to_string(path).unwrap(), "user change");
    fs::remove_dir_all(dir).unwrap();
}
