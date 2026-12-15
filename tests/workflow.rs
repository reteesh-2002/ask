use std::{
    fs,
    io::Write,
    os::unix::fs::PermissionsExt,
    process::{Command, Stdio},
};
#[test]
fn offline_workflows() {
    let dir = std::env::temp_dir().join(format!("ask-flow-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let curl = dir.join("curl");
    fs::write(&curl,r#"#!/bin/sh
case "$*" in
 *tags*) echo '{"models":[{"name":"fixture"}]}' ;;
 *) /usr/bin/cat >> requests
 echo '{"response":"<!DOCTYPE html><html>OK</html>","done":true,"eval_count":8,"done_reason":"stop"}' ;;
esac"#).unwrap();
    fs::set_permissions(&curl, fs::Permissions::from_mode(0o700)).unwrap();
    let run = |args: &[&str], input: &str| {
        let mut child = Command::new(env!("CARGO_BIN_EXE_ask"))
            .current_dir(&dir)
            .env("XDG_CONFIG_HOME", &dir)
            .env("ASK_MODEL", "fixture")
            .env("PATH", &dir)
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
        child.wait_with_output().unwrap()
    };
    let args = ["create a snake game in html", "--output", "game.html"];
    let preview = run(&["create a snake game in html", "--preview"], "");
    let body: serde_json::Value = serde_json::from_slice(&preview.stdout).unwrap();
    assert_eq!(body["options"]["num_predict"], 2048);
    assert!(run(&args, "").status.success());
    assert_eq!(
        fs::read_to_string(dir.join("game.html")).unwrap(),
        "<!DOCTYPE html><html>OK</html>\n"
    );
    assert!(!run(&args, "").status.success());
    assert!(
        run(&["chat"], "alpha\nbeta\n/clear\ngamma\n/exit\n")
            .status
            .success()
    );
    let requests = fs::read(dir.join("requests")).unwrap();
    let turns: Vec<_> = serde_json::Deserializer::from_slice(&requests)
        .into_iter::<serde_json::Value>()
        .map(Result::unwrap)
        .collect();
    assert_eq!(turns.len(), 4);
    assert!(turns[2]["prompt"].as_str().unwrap().contains("alpha"));
    assert!(!turns[3]["prompt"].as_str().unwrap().contains("alpha"));
    for name in ["curl", "game.html", "requests"] {
        fs::remove_file(dir.join(name)).unwrap();
    }
    fs::remove_dir(dir).unwrap();
}
