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
 *ps*) if [ -f busy ]; then echo '{"models":[{"name":"other"}]}'; else echo '{"models":[]}'; fi ;;
 *tags*) echo '{"models":[{"name":"fixture"},{"name":"granite3.1-moe:1b"},{"name":"qwen3:1.7b"}]}' ;;
 *chat*|*generate*) if [ -f cutoff ]; then /usr/bin/cat >/dev/null
 echo '{"message":{"content":"PARTIAL_SOURCE"},"response":"PARTIAL_SOURCE","done_reason":"length","done":true}'
 exit 0
 fi
 case "$*" in
 *chat*) /usr/bin/cat >> requests
 echo '{"message":{"content":"OK"},"done":true}' ;;
 *) /usr/bin/cat >> requests
 echo '{"response":"<!DOCTYPE html><html>OK</html>","done":true,"eval_count":8,"done_reason":"stop"}' ;;
esac ;;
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
            .stderr(Stdio::piped())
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
    let document = dir.join("update.txt");
    fs::write(&document, "PRIVATE_FIXTURE").unwrap();
    std::os::unix::fs::symlink("update.txt", dir.join("alias.txt")).unwrap();
    let check = run(
        &["chat"],
        "/summarize @alias.txt\n/summarize @update.txt\nhello\n/exit\n",
    );
    assert!(String::from_utf8_lossy(&check.stderr).contains("Links refused"));
    let data = fs::read(dir.join("requests")).unwrap();
    let requests = serde_json::Deserializer::from_slice(&data)
        .into_iter::<serde_json::Value>()
        .map(Result::unwrap)
        .collect::<Vec<_>>();
    assert_eq!(requests.len(), 2);
    assert!(
        requests[0]["prompt"]
            .as_str()
            .unwrap()
            .contains("PRIVATE_FIXTURE")
    );
    assert!(!requests[1].to_string().contains("PRIVATE_FIXTURE"));
    fs::write(&document, "X".repeat(3300)).unwrap();
    assert!(!run(&["summarize", "@update.txt"], "").status.success());
    assert!(!run(&["summarize", "@../update.txt"], "").status.success());
    for name in ["alias.txt", "update.txt", "requests"] {
        fs::remove_file(dir.join(name)).unwrap();
    }
    let session = run(
        &["chat", "--model", "auto"],
        "/model\n/model missing\n/model\nhello\ndebug error\n/stats\n/model fixture\n/model\n/exit\n",
    );
    let log = String::from_utf8(session.stdout).unwrap();
    assert_eq!(log.matches("model auto (--model)").count(), 2);
    assert!(log.contains("model switches 1") && log.contains("model fixture (session)"));
    let data = fs::read(dir.join("requests")).unwrap();
    let turns = serde_json::Deserializer::from_slice(&data)
        .into_iter::<serde_json::Value>()
        .map(Result::unwrap)
        .collect::<Vec<_>>();
    assert_eq!(turns[0]["model"], "granite3.1-moe:1b");
    assert_eq!(turns[1]["model"], "qwen3:1.7b");
    assert_eq!(turns[1]["keep_alive"], 0);
    fs::remove_file(dir.join("requests")).unwrap();
    fs::write(dir.join("busy"), "").unwrap();
    let blocked = run(&["chat"], "/model auto\n/model\n/exit\n");
    assert!(
        String::from_utf8(blocked.stdout)
            .unwrap()
            .contains("model fixture (ASK_MODEL)")
    );
    assert!(!dir.join("requests").exists());
    fs::remove_file(dir.join("busy")).unwrap();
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
        run(&["chat"], "alpha\n/unknown\nupdate the css for snake.html\nypdate ir\n?\nbeta\n/clear\ngamma\n/exit\n")
            .status
            .success()
    );
    let requests = fs::read(dir.join("requests")).unwrap();
    let turns: Vec<_> = serde_json::Deserializer::from_slice(&requests)
        .into_iter::<serde_json::Value>()
        .map(Result::unwrap)
        .collect();
    assert_eq!(turns.len(), 4);
    assert!(turns[0].get("messages").is_none());
    let pairs = |i: usize| {
        turns[i]["messages"]
            .as_array()
            .expect("chat request missing messages")
            .iter()
            .skip(1)
            .map(|m| (m["role"].as_str().unwrap(), m["content"].as_str().unwrap()))
            .collect::<Vec<_>>()
    };
    assert_eq!(pairs(1), vec![("user", "alpha")]);
    assert_eq!(
        pairs(2),
        vec![("user", "alpha"), ("assistant", "OK"), ("user", "beta")]
    );
    assert_eq!(pairs(3), vec![("user", "gamma")]);
    fs::write(dir.join("cutoff"), "").unwrap();
    let interrupted = run(&["chat"], "create a game\n/stats\n/exit\n");
    assert!(String::from_utf8_lossy(&interrupted.stderr).contains("PARTIAL_SOURCE"));
    assert!(String::from_utf8_lossy(&interrupted.stdout).contains("failures 1"));
    let output = run(&["--output", "unfinished.html", "create a game"], "");
    assert!(!output.status.success() && output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Incomplete code preview"));
    assert!(!dir.join("unfinished.html").exists());
    let cmd = run(&["--cmd", "example"], "");
    assert!(!String::from_utf8_lossy(&cmd.stderr).contains("PARTIAL_SOURCE"));
    for name in ["cutoff", "curl", "game.html", "requests"] {
        fs::remove_file(dir.join(name)).unwrap();
    }
    fs::remove_dir(dir).unwrap();
}
