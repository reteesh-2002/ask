#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    Find(String),
    Select(usize),
    Summarize,
    Stats,
    App(String),
    Open,
}

fn valid_name(s: &str) -> Result<String, String> {
    if s.is_empty()
        || s.starts_with('.')
        || s.starts_with('-')
        || s.ends_with('.')
        || s.contains("..")
        || matches!(
            s,
            "find" | "then" | "select" | "summarize" | "stats" | "app" | "open"
        )
        || !s
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return Err(format!("invalid name: {s}"));
    }
    Ok(s.to_string())
}

fn parse_usize(s: &str) -> Result<usize, String> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("invalid index: {s}"));
    }
    s.parse::<usize>()
        .ok()
        .filter(|i| (1..=20).contains(i))
        .ok_or_else(|| format!("invalid index: {s}"))
}

pub fn parse(text: &str) -> Result<Vec<Step>, String> {
    if text.len() > 512 {
        return Err("Plan too long".into());
    }
    if text.bytes().any(|b| b.is_ascii_control()) {
        return Err("control characters not allowed".into());
    }
    let tokens: Vec<&str> = text.split(' ').filter(|s| !s.is_empty()).collect();
    match tokens.as_slice() {
        ["stats"] => Ok(vec![Step::Stats]),
        ["find", name] => Ok(vec![Step::Find(valid_name(name)?)]),
        ["find", name, "then", "select", n] => Ok(vec![
            Step::Find(valid_name(name)?),
            Step::Select(parse_usize(n)?),
        ]),
        ["find", name, "then", "select", n, "then", "summarize"] => Ok(vec![
            Step::Find(valid_name(name)?),
            Step::Select(parse_usize(n)?),
            Step::Summarize,
        ]),
        ["app", name] => Ok(vec![Step::App(valid_name(name)?)]),
        ["app", name, "then", "open"] => Ok(vec![Step::App(valid_name(name)?), Step::Open]),
        _ => Err("invalid step grammar".into()),
    }
}

use crate::{clean, stream};
use serde_json::{Value, json};
use std::io::{BufRead, IsTerminal};

pub fn preview(text: &str) -> Result<String, String> {
    let steps = parse(text)?;
    Ok(format!(
        "Preview only · {} steps · {text}\nUse /run {text} to start.",
        steps.len()
    ))
}
pub fn suggest(q: &str, base: &Value) -> Result<String, String> {
    let mut body = base.clone();
    crate::route(&mut body, false, false)?;
    body["system"] = json!(
        "Return a JSON object with a single plan string. Allowed forms: stats, find NAME, find NAME then select N, find NAME then select N then summarize, app NAME, app NAME then open. Use a literal name and number from the question only. If unclear use none."
    );
    body["format"] = json!({"type":"object","required":["plan"],"additionalProperties":false,"properties":{"plan":{"type":"string"}}});
    body["prompt"] = json!(q);
    body["options"]["num_predict"] = json!(64);
    body["options"]["temperature"] = json!(0);
    let raw = stream::generate(&body, stream::Output::Buffered)?;
    let reply: Value = serde_json::from_str(&raw).map_err(|_| "Invalid plan")?;
    if reply.as_object().is_none_or(|o| o.len() != 1) {
        return Err("Invalid proposal".into());
    }
    let text = reply["plan"].as_str().ok_or("Missing plan")?;
    for step in parse(text)? {
        let literal = match step {
            Step::Find(s) | Step::App(s) => s,
            Step::Select(i) => i.to_string(),
            Step::Open => "open".into(),
            Step::Summarize => "summarize".into(),
            Step::Stats => "stats".into(),
        };
        if !q
            .split_whitespace()
            .any(|word| word.trim_matches([',', '?']).eq_ignore_ascii_case(&literal))
        {
            return Err("Ambiguous proposal. Specify exact arguments.".into());
        }
    }
    preview(text)
}
pub fn run(
    text: &str,
    base: &Value,
    input: &mut (impl BufRead + IsTerminal),
) -> Result<String, String> {
    let plan = parse(text)?;
    let mut paths = Vec::new();
    let mut report = Vec::new();
    let mut selected = None;
    for step in &plan {
        match step {
            Step::Stats => report
                .push(crate::system::lookup("stats", false, false).ok_or("Stats unavailable")?),
            Step::App(name) => {
                report.push(crate::apps::info(name).ok_or("No matching application")?)
            }
            Step::Open => {
                if let Step::App(name) = &plan[0] {
                    report.push(crate::apps::open(name, input)?)
                }
            }
            Step::Find(name) => {
                let results = crate::search::find(std::path::Path::new("."), name, &|| false)?;
                if results.paths.is_empty() {
                    return Err("No workspace matches".into());
                }
                if results.limited || results.skipped != 0 {
                    report.push("Partial search results".into())
                }
                paths = results.paths;
                for (i, p) in paths.iter().enumerate() {
                    report.push(format!("{}. {p}", i + 1))
                }
            }
            Step::Select(i) => {
                let path = paths.get(i - 1).ok_or("No such result")?;
                report.push(format!("Selected {path}"));
                selected = Some(path.clone());
            }
            Step::Summarize => {
                use std::os::unix::fs::MetadataExt;
                let path = selected.as_deref().ok_or("Select a file first")?;
                if !input.is_terminal() || !std::io::stderr().is_terminal() {
                    return Err("Preview only. Interactive file approval required.".into());
                }
                let identity = || {
                    std::fs::symlink_metadata(path)
                        .map(|m| (m.dev(), m.ino(), m.len(), m.ctime(), m.ctime_nsec()))
                        .map_err(|e| e.to_string())
                };
                let before = identity()?;
                eprint!("Send {} to local Ollama for summary? [y/N] ", clean(path));
                let mut reply = String::new();
                input.read_line(&mut reply).map_err(|e| e.to_string())?;
                if reply.trim() != "y" {
                    return Ok("Cancelled.".into());
                }
                if before != identity()? {
                    return Err("File changed. Cancelled.".into());
                }
                let mut body = base.clone();
                crate::personal::summary(&mut body, path)?;
                if before != identity()? {
                    return Err("File changed. Cancelled.".into());
                }
                crate::route(&mut body, false, false)?;
                report.push(stream::generate(&body, stream::Output::Buffered)?);
            }
        }
    }
    Ok(report.join("\n"))
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix() {
        for i in 1..=20 {
            assert!(preview(&format!("find report.txt then select {i} then summarize")).is_ok())
        }
        for v in [
            "stats",
            "find demo",
            "app notes",
            "app notes then open",
            "find x then select 1",
        ] {
            assert!(preview(v).is_ok())
        }
        for v in ["0", "21", "-1", "1x", "9999"] {
            assert!(preview(&format!("find x then select {v}")).is_err())
        }
        for name in ["../x", "/tmp", "-x", ".foo", "a;b"] {
            for tail in [
                "",
                " then select 1",
                " then select 2 then summarize",
                " then open",
            ] {
                assert!(preview(&format!("find {name}{tail}")).is_err())
            }
        }
    }
    #[test]
    fn valid_prefixes_and_chains() {
        assert_eq!(
            parse("find report.txt").unwrap(),
            vec![Step::Find("report.txt".into())]
        );
        assert_eq!(
            parse("find report then select 2").unwrap(),
            vec![Step::Find("report".into()), Step::Select(2)]
        );
        assert_eq!(
            parse("find report then select 2 then summarize").unwrap(),
            vec![
                Step::Find("report".into()),
                Step::Select(2),
                Step::Summarize
            ]
        );
        assert_eq!(parse("stats").unwrap(), vec![Step::Stats]);
        assert_eq!(
            parse("app notes-1").unwrap(),
            vec![Step::App("notes-1".into())]
        );
        assert_eq!(
            parse("app notes-1 then open").unwrap(),
            vec![Step::App("notes-1".into()), Step::Open]
        );
    }

    #[test]
    fn rejects_invalid_prefixes_traversal_separators_and_ambiguity() {
        for bad in [
            "",
            "   ",
            "select 1",
            "summarize",
            "open",
            "find",
            "find a then",
            "find a then select",
            "find a then open",
            "app a then",
            "stats open",
            "find a then select 1 then summarize extra",
            "find ..",
            "find .",
            "find a..b",
            "find a/b",
            "find a\\b",
            "app a:b",
            "find a;stats",
            "find -rf",
            "find .env",
            "find then",
            "app open",
            "find a\nstats",
            "find a then select +1",
            "find a then select -1",
        ] {
            assert!(parse(bad).is_err(), "expected err for {bad:?}");
        }
    }
}
