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
