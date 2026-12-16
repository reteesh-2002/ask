use serde_json::Value;
use std::collections::HashSet;

fn is_remote(m: &Value, name: &str) -> bool {
    !m["remote_host"].is_null()
        || !m["remote_model"].is_null()
        || name.to_ascii_lowercase().contains("cloud")
}

fn model_name(m: &Value) -> Option<&str> {
    m.get("name")
        .or_else(|| m.get("model"))
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
}

fn digest_prefix(m: &Value) -> String {
    match m
        .get("digest")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
    {
        Some(d) => d
            .strip_prefix("sha256:")
            .unwrap_or(d)
            .chars()
            .take(12)
            .collect(),
        None => "unknown".to_string(),
    }
}

pub fn render(tags: &serde_json::Value, resident: Option<&serde_json::Value>) -> String {
    let loaded: Option<HashSet<&str>> = resident
        .and_then(|v| v.get("models"))
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter_map(model_name).collect());

    let Some(models) = tags.get("models").and_then(Value::as_array) else {
        return "No local models.\n".to_string();
    };

    let mut lines = Vec::new();
    for m in models {
        let Some(name) = model_name(m) else { continue };
        if is_remote(m, name) {
            continue;
        }
        let disk = m.get("size").and_then(Value::as_u64).map_or_else(
            || "unknown".to_string(),
            |b| format!("{:.1} MiB", b as f64 / 1_048_576.0),
        );
        let digest = digest_prefix(m);
        let state = match &loaded {
            Some(set) if set.contains(name) => "loaded",
            Some(_) => "unloaded",
            None => "unknown",
        };
        lines.push(format!("{name}\t{disk}\t{digest}\t{state}"));
    }

    if lines.is_empty() {
        "No local models.\n".to_string()
    } else {
        format!("{}\n", lines.join("\n"))
    }
}

pub fn explain(base: &Value, source: &str, q: &str, context: bool) -> String {
    if q.is_empty() {
        return "Use /route QUESTION".into();
    }
    if let Some(tool) = crate::local::parse(q, None) {
        return tool
            .run(true, &mut std::io::stdin().lock())
            .unwrap_or_else(|e| e);
    }
    if let Some(info) = crate::system::lookup(q, true, context) {
        return info;
    }
    if let Some(crate::personal::Action::Package(_)) = crate::personal::parse(q) {
        return "Local package lookup · no inference".into();
    }
    let technical = crate::workflow::coding(q)
        || crate::workflow::diagnostic(q)
        || q.starts_with("/edit ")
        || crate::project::parse(q).is_some();
    let mut body = base.clone();
    let reason = if base["model"] != "auto" {
        "fixed choice"
    } else if technical {
        "auto · code or diagnostics"
    } else {
        "auto · routine"
    };
    let _ = crate::route(&mut body, technical, true);
    let name = body["model"].as_str().unwrap_or_default();
    let available = match crate::tags() {
        Ok(t) => match crate::local_models(&t) {
            Ok(models) if models.contains(&name) => "installed",
            Ok(_) => "missing",
            Err(_) => "unknown",
        },
        Err(_) => "inventory unavailable",
    };
    let busy = base["model"] == "auto"
        && crate::get("http://127.0.0.1:11434/api/ps")
            .ok()
            .and_then(|p| p["models"].as_array().map(|a| !a.is_empty()))
            .unwrap_or(false);
    format!(
        "{name} · {reason} ({source}) · {available}{} · {} threads · {} context · no generation",
        if busy { " · busy, auto deferred" } else { "" },
        body["options"]["num_thread"],
        body["options"]["num_ctx"]
    )
}
#[cfg(test)]
mod tests {
    use super::render;
    use serde_json::json;

    #[test]
    fn renders_local_skips_remote_and_handles_resident() {
        let tags = json!({"models": [
            {"name": "llama3.2:3b", "size": 2_097_152, "digest": "sha256:abcdef0123456789"},
            {"name": "qwen2.5:7b", "size": 1_048_576, "digest": "1122334455667788"},
            {"name": "gpt-oss:cloud", "size": 0, "digest": "sha256:deadbeef"},
            {"name": "priv:latest", "remote_host": "https://ollama.com"}
        ]});
        let ps = json!({"models": [{"name": "llama3.2:3b"}]});
        assert_eq!(
            render(&tags, Some(&ps)),
            "llama3.2:3b\t2.0 MiB\tabcdef012345\tloaded\nqwen2.5:7b\t1.0 MiB\t112233445566\tunloaded\n"
        );
        assert_eq!(
            render(&tags, None),
            "llama3.2:3b\t2.0 MiB\tabcdef012345\tunknown\nqwen2.5:7b\t1.0 MiB\t112233445566\tunknown\n"
        );
    }
}
