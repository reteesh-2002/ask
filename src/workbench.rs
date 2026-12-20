use std::{collections::HashSet, env, os::unix::fs::PermissionsExt, path::Path};

pub fn capabilities() -> serde_json::Value {
    let executable = |p: &Path| {
        p.metadata()
            .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    };
    let available = |name: &str| {
        env::split_paths(&env::var_os("PATH").unwrap_or_default())
            .any(|d| d.is_absolute() && executable(&d.join(name)))
    };
    let sibling =
        |name: &str| env::current_exe().is_ok_and(|p| executable(&p.with_file_name(name)));
    serde_json::json!({
    "version":env!("CARGO_PKG_VERSION"),"cpu_threads_visible":std::thread::available_parallelism().ok().map(usize::from),
    "wayland_env":env::var_os("WAYLAND_DISPLAY").is_some(),"selection_tools":available("wl-paste") && available("timeout"),
    "ollama_on_path":available("ollama"),"llama_server_on_path":available("llama-server"),
    "desktop_sibling":sibling("ask-desktop"),"specialist_sibling":sibling("ask-specialist"),
    "selection_bytes":crate::document::LIMIT,
    "offline_actions":["format json","minify json","unique lines","trim lines","sort lines","word count","highlights","related in files: WORDS"]
    })
}

pub fn transform(text: &str, question: &str, preview: bool) -> Option<String> {
    let q = question.trim().to_ascii_lowercase();
    if !matches!(
        q.as_str(),
        "unique lines" | "trim lines" | "sort lines" | "word count"
    ) {
        return None;
    }
    if preview {
        return Some(serde_json::json!({"local":q,"ollama":false}).to_string());
    }
    if q == "word count" {
        return Some(format!(
            "{} words · {} lines · {} characters",
            text.split_whitespace().count(),
            text.lines().count(),
            text.chars().count()
        ));
    }
    let mut lines: Vec<_> = text.lines().collect();
    match q.as_str() {
        "unique lines" => {
            let mut seen = HashSet::new();
            lines.retain(|s| seen.insert(*s));
        }
        "trim lines" => lines.iter_mut().for_each(|s| *s = s.trim()),
        _ => lines.sort_unstable(),
    }
    Some(lines.join("\n"))
}

#[test]
fn transforms() {
    assert_eq!(
        transform("猫\nz\n猫", "unique lines", false).unwrap(),
        "猫\nz"
    );
    assert_eq!(transform(" b \n a ", "trim lines", false).unwrap(), "b\na");
    assert_eq!(transform("b\na", "sort lines", false).unwrap(), "a\nb");
    assert!(
        !transform("PRIVATE", "word count", true)
            .unwrap()
            .contains("PRIVATE")
    );
}
