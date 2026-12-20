use std::path::{Path, PathBuf};

pub fn inspect(text: &str, question: &str, preview: bool) -> Option<Result<String, String>> {
    let paths: Vec<_> = text
        .trim()
        .lines()
        .take(6)
        .map(|s| {
            let s = s.trim();
            let s = s
                .strip_prefix('"')
                .and_then(|x| x.strip_suffix('"'))
                .unwrap_or(s);
            s.strip_prefix("file://").unwrap_or(s)
        })
        .collect();
    if paths.is_empty()
        || !paths
            .iter()
            .all(|s| s.starts_with('/') || s.starts_with("~/"))
    {
        return None;
    }
    let q = question
        .trim()
        .trim_end_matches(['?', '.', '!'])
        .to_lowercase()
        .replace("what's", "what is");
    // Expansion is scoped to this explicit action. No index or user data persists.
    let related = q.strip_prefix("related in files: ").map(|raw| {
        let mut words = vec![raw];
        for group in [
            "cv resume résumé curriculum",
            "memory ram rss",
            "cpu processor",
            "release rollout deployment deploy",
            "error failure failed crash",
            "battery power charge",
            "salary compensation wages",
        ] {
            if raw
                .split(|c: char| !c.is_alphanumeric())
                .any(|w| group.split_whitespace().any(|k| k == w))
            {
                words.push(group);
            }
        }
        words.join(" ")
    });
    let query = q
        .strip_prefix("find in this file: ")
        .or_else(|| q.strip_prefix("find in these files: "))
        .or(related.as_deref())
        .map(str::trim)
        .filter(|v| !v.is_empty());
    let summarize = matches!(
        q.as_str(),
        "summarize these files" | "summarize this file" | "summarize files"
    );
    if query.is_none()
        && !summarize
        && !matches!(
            q.as_str(),
            "what is in that file path"
                | "what is in this file path"
                | "what is in this path"
                | "what is in that path"
                | "what is in this file"
                | "what is in that file"
                | "what is inside this file"
                | "what is inside that file"
                | "what does this file contain"
                | "what does that file contain"
                | "read this file"
                | "show file contents"
                | "summarize this file"
                | "explain this file"
                | "what is in it"
                | "what is in this"
                | "what is in that"
        )
    {
        return None;
    }
    if paths.len() > 5 || paths.iter().any(|p| p.len() > 4096) {
        return Some(Err("Choose up to five local text paths.".into()));
    }
    if paths.len() > 1 && query.is_none() && !summarize {
        return Some(Err(
            "Use summarize these files or find in these files: WORDS.".into(),
        ));
    }
    if preview {
        return Some(Ok(
            serde_json::json!({"local":"inspect selected file","ollama":false}).to_string(),
        ));
    }
    let multiple = paths.len() > 1;
    let mut seen = std::collections::BTreeSet::new();
    let answers = paths
        .into_iter()
        .filter(|raw| seen.insert(*raw))
        .map(|raw| describe(raw, query, summarize, multiple))
        .collect::<Result<Vec<_>, _>>();
    Some(answers.map(|v| v.join("\n\n")))
}

fn describe(
    raw: &str,
    query: Option<&str>,
    summarize: bool,
    multiple: bool,
) -> Result<String, String> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .ok_or("Missing home directory.")?;
    let relative = if let Some(rest) = raw.strip_prefix("~/") {
        Path::new(rest)
    } else {
        Path::new(raw)
            .strip_prefix(&home)
            .map_err(|_| "Select a text file inside your home folder.")?
    };
    if relative.is_absolute() || raw.split('/').any(|p| matches!(p, "." | "..")) {
        return Err("Select a direct path without traversal.".into());
    }
    let ext = relative
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !matches!(
        ext.as_str(),
        "html" | "htm" | "md" | "txt" | "rs" | "js" | "css" | "toml" | "py"
    ) {
        return Err("Select a supported text or source file (HTML, Markdown, TXT, Rust, JS, CSS, TOML or Python).".into());
    }
    let (text, ..) = crate::edit::read_under(&home, relative)?;
    let name = relative.file_name().unwrap().to_string_lossy();
    let name = if multiple {
        relative.to_string_lossy()
    } else {
        name
    };
    if query.is_some() || summarize {
        let hits = crate::retrieval::rank(&text, query, if multiple { 650 } else { 1600 });
        let mut citations = Vec::new();
        for line in hits
            .iter()
            .flat_map(|s| s.lines())
            .take(if multiple { 4 } else { 8 })
        {
            if let Some((n, _)) = text.lines().enumerate().find(|(_, s)| s.contains(line)) {
                citations.push(format!("{name}:{} · {line}", n + 1))
            }
        }
        return Ok(if citations.is_empty() {
            format!("{name} · No matching passages in this file.")
        } else {
            citations.join("\n")
        });
    }
    let mut out = format!(
        "{name} · {} lines · {} bytes",
        text.lines().count(),
        text.len()
    );
    if matches!(ext.as_str(), "html" | "htm") {
        let lower = text.to_ascii_lowercase();
        if let Some(title) = lower
            .find("<title>")
            .map(|i| i + 7)
            .and_then(|i| lower[i..].find("</title>").map(|j| &text[i..i + j]))
        {
            out.push_str(&format!("\nPage title · {}", title.trim()));
        }
        let mut labels = Vec::new();
        let mut skip = None;
        for part in text.split('<').skip(1) {
            let Some((tag, body)) = part.split_once('>') else {
                continue;
            };
            let kind = tag
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            if let Some(end) = skip {
                if kind != end {
                    continue;
                }
                skip = None;
            } else if kind == "script" || kind == "style" {
                skip = Some(if kind == "script" {
                    "/script"
                } else {
                    "/style"
                });
                continue;
            }
            let label = body.trim();
            if !label.is_empty()
                && kind != "title"
                && label.len() < 120
                && !labels.contains(&label)
                && labels.len() < 12
            {
                labels.push(label)
            }
        }
        if !labels.is_empty() {
            out.push_str(&format!("\nPage text · {}", labels.join(" · ")))
        }
        let scripts: Vec<_> = text
            .split(['"', '\''])
            .filter_map(|s| s.split('?').next())
            .filter(|s| s.ends_with(".js") && s.len() < 100 && !s.contains(char::is_whitespace))
            .take(5)
            .collect();
        if !scripts.is_empty() {
            out.push_str(&format!("\nScript references · {}", scripts.join(", ")))
        }
        out.push_str("\nStatic HTML only. Scripts were not run.");
    } else {
        out.push_str("\nSource excerpts\n");
        out.push_str(&crate::document::highlights(&text))
    }
    out.truncate(out.floor_char_boundary(1600));
    Ok(out)
}
