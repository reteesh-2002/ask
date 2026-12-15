use std::process::Command;

#[test]
fn profiles_and_local_hint() {
    let root = std::env::temp_dir().join(format!("ask-profile-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_ask"))
            .env("XDG_CONFIG_HOME", &root)
            .env_remove("ASK_MODEL")
            .args(args)
            .output()
            .unwrap()
    };
    let preview = |args: &[&str]| -> serde_json::Value {
        let result = run(args);
        assert!(result.status.success(), "{:?}", result.stderr);
        serde_json::from_slice(&result.stdout).unwrap()
    };
    assert!(run(&["settings", "threads", "1"]).status.success());
    assert!(!run(&["settings", "threads", "0"]).status.success());
    assert!(run(&["settings", "profile", "low"]).status.success());
    let low = preview(&["--preview", "test"]);
    assert_eq!(
        low["options"],
        serde_json::json!({"num_thread":1,"num_ctx":2048,"num_predict":256})
    );
    assert_eq!(low["keep_alive"], "30s");
    let balanced = preview(&["--preview", "--profile", "balanced", "test"]);
    assert_eq!(balanced["options"]["num_thread"], 1);
    assert_eq!(balanced["options"]["num_ctx"], 4096);
    assert_eq!(balanced["keep_alive"], "2m");
    assert_eq!(preview(&["--preview", "test"]), low);
    let hint = run(&["--fix", "error: permission denied"]);
    assert!(hint.status.success());
    assert!(String::from_utf8_lossy(&hint.stderr).contains("0 generated tokens"));
    for file in ["threads", "profile"] {
        std::fs::remove_file(root.join("ask").join(file)).unwrap();
    }
    std::fs::remove_dir(root.join("ask")).unwrap();
    std::fs::remove_dir(root).unwrap();
}
