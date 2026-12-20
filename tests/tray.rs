use std::{fs, process::Command};

#[test]
fn tray_preference_is_persistent_and_validated() {
    let root = std::env::temp_dir().join(format!("ask-tray-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_ask"))
            .env("XDG_CONFIG_HOME", &root)
            .arg("settings")
            .args(args)
            .output()
            .unwrap()
    };
    assert!(String::from_utf8_lossy(&run(&[]).stdout).contains("System tray: on"));
    assert!(run(&["tray", "off"]).status.success());
    assert!(!run(&["tray", "invalid"]).status.success());
    assert!(String::from_utf8_lossy(&run(&[]).stdout).contains("System tray: off"));
    assert!(run(&["tray", "on"]).status.success());
    assert_eq!(fs::read_to_string(root.join("ask/tray")).unwrap(), "on");
    fs::remove_dir_all(root).unwrap();
}
