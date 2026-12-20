use std::{
    fs,
    io::Write,
    os::unix::fs::PermissionsExt,
    process::{Command, Stdio},
};
#[test]
fn scoped_opt_in_preferences() {
    let dir = std::env::temp_dir().join(format!("ask-pref-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
    fs::create_dir(dir.join("other")).unwrap();
    let chat = |folder: &str, args: &[&str], input: &str| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ask"));
        let mut child = cmd
            .current_dir(dir.join(folder))
            .env("XDG_CONFIG_HOME", &dir)
            .env("PATH", "")
            .env_remove("ASK_MODEL")
            .arg("chat")
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success());
        String::from_utf8(out.stdout).unwrap()
    };
    let prefs = dir.join("ask-preferences");
    chat("", &["--private"], "/remember global style technical\n");
    assert!(!prefs.exists());
    chat(
        "",
        &[],
        "/remember global language english\n/remember project language hinglish\n",
    );
    assert!(chat("", &[], "/memory\n").contains("project language · hinglish"));
    assert!(!chat("other", &[], "/memory\n").contains("hinglish"));
    assert!(!chat("", &["--private"], "/memory\n").contains("hinglish"));
    chat(
        "",
        &[],
        "/forget project language\n/forget global language\n",
    );
    chat(
        "",
        &[],
        "/remember global style concise\n/remember project style detailed\n/remember project model auto\n",
    );
    let out = chat("", &[], "/model\n/memory\n");
    assert!(
        out.contains("auto (project)") && out.contains("detailed") && out.contains("concise"),
        "{out}"
    );
    assert!(chat("", &["--model", "fixture"], "/model\n").contains("fixture (--model)"));
    let out = chat("other", &[], "/memory\n");
    assert!(out.contains("concise") && !out.contains("detailed"));
    assert!(!chat("", &["--private"], "/memory\n/forget global style\n").contains("concise"));
    for entry in fs::read_dir(&prefs).unwrap() {
        assert_eq!(
            entry.unwrap().metadata().unwrap().permissions().mode() & 0o777,
            0o600
        )
    }
    fs::write(prefs.join("v1-global-style"), "invalid").unwrap();
    assert!(chat("other", &[], "/model\n").contains("model"));
    chat(
        "",
        &[],
        "/forget global style\n/forget project style\n/forget project model\n",
    );
    assert_eq!(fs::read_dir(&prefs).unwrap().count(), 0);
    fs::remove_dir_all(dir).unwrap();
}
