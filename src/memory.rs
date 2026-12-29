// src/memory.rs
use std::fs;
use std::path::Path;

use serde_json::{Value, json};
pub enum View {
    Raw,
    Grouped,
    Analyze(Value),
}
pub fn report(view: View) -> String {
    let Ok(self_status) = fs::read_to_string("/proc/self/status") else {
        return "Process readings unavailable".into();
    };
    let Some(uid) = parse_uid(&self_status) else {
        return "Process readings unavailable".into();
    };
    let Ok(entries) = fs::read_dir("/proc") else {
        return "Process readings unavailable".into();
    };

    let mut procs: Vec<(String, u64)> = entries
        .flatten()
        .filter_map(|entry| {
            let pid = entry.file_name().into_string().ok()?;
            if pid.is_empty() || !pid.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let status = fs::read_to_string(Path::new("/proc").join(pid).join("status")).ok()?;
            parse_proc(&status, uid)
        })
        .collect();

    if procs.is_empty() {
        return "Process readings unavailable".into();
    }
    if !matches!(view, View::Raw) {
        let groups = crate::group::group(procs);
        let mut lines = Vec::new();
        for (i, (name, count, kib)) in groups.iter().take(5).enumerate() {
            lines.push(format!(
                "{}{} · {:.1} MiB across {count} process{}",
                if i == 0 { "Largest group · " } else { "" },
                name,
                *kib as f64 / 1024.,
                if *count == 1 { "" } else { "es" }
            ));
        }
        lines.push(
            "Grouped by process name. Shared RSS pages can be counted more than once.".into(),
        );
        let model_kib: u128 = groups
            .iter()
            .filter(|(name, _, _)| {
                matches!(name.as_str(), "ollama" | "llama-server" | "ollama_llama_se")
            })
            .map(|(_, _, rss)| *rss)
            .sum();
        if model_kib > 0 {
            lines.push(format!(
                "Model process RSS {:.1} MiB. Resident memory alone cannot show active inference.",
                model_kib as f64 / 1024.
            ));
        }
        let sample = crate::system::sample_ram();
        if let Some((used, total)) = sample {
            lines.push(format!(
                "{:.2} GiB available of {:.2} GiB. One sample cannot establish memory pressure.",
                (total - used) as f64 / 1048576.,
                total as f64 / 1048576.
            ));
        } else {
            lines.push("System RAM unavailable.".into())
        }
        if let View::Analyze(mut body) = view {
            let evidence = json!({"groups":groups.iter().take(5).map(|(_,count,kib)|json!({"count":count,"rss_mib":*kib as f64/1024.})).collect::<Vec<_>>(),"available_percent":sample.map(|(u,t)|100.*(t-u) as f64/t as f64)});
            lines.push(match advise(&mut body, evidence, groups[0].1) {
                Ok(text) => text.to_owned(),
                Err(e) => format!("Local readings only · {e}"),
            })
        }
        return lines.join("\n");
    }
    format!(
        "Your five largest visible processes by RSS (shared pages can overlap)\n{}",
        format_top(&mut procs)
    )
}

fn advise(body: &mut Value, evidence: Value, count: usize) -> Result<&'static str, String> {
    crate::route(body, false, false)?;
    body["system"] = json!(
        "Choose a safe next step for interpreting RSS. windows for a multi-process leader, compare for a follow-up sample, or inspect for detailed per-process readings. Return only JSON."
    );
    body["prompt"] = json!(evidence.to_string());
    let allowed = steps(count);
    body["format"] = json!({"type":"object","required":["step"],"additionalProperties":false,"properties":{"step":{"type":"string","enum":allowed}}});
    body["options"]["num_predict"] = json!(24);
    body["options"]["temperature"] = json!(0);
    let answer = crate::stream::generate(body, crate::stream::Output::Buffered)?;
    validate(&answer, count)
}
fn steps(count: usize) -> &'static [&'static str] {
    if count > 1 {
        &["windows", "compare", "inspect"]
    } else {
        &["compare", "inspect"]
    }
}
fn validate(raw: &str, count: usize) -> Result<&'static str, String> {
    let bad = "Unverified suggestion withheld";
    let v: Value = serde_json::from_str(raw).map_err(|_| bad)?;
    if v.as_object().is_none_or(|obj| obj.len() != 1) {
        return Err(bad.into());
    }
    match v["step"].as_str() {
        Some("windows") if count > 1 => Ok(
            "If this group belongs to a desktop app, check its unused windows and compare memory after closing one.",
        ),
        Some("compare") => Ok("Repeat /topmem during a slowdown and compare available memory."),
        Some("inspect") => {
            Ok("Run /topmem raw to check whether a single process dominates the group.")
        }
        _ => Err(bad.into()),
    }
}
#[test]
fn rejects_invented_advice() {
    assert!(!steps(1).contains(&"windows"));
    for raw in [
        r#"{"step":"windows"}"#,
        r#"{"step":"compare","available":123}"#,
        "run command",
    ] {
        assert!(validate(raw, 1).is_err())
    }
}
fn parse_uid(status: &str) -> Option<u32> {
    status.lines().find_map(|line| {
        line.strip_prefix("Uid:")?
            .split_whitespace()
            .next()?
            .parse()
            .ok()
    })
}

fn parse_proc(status: &str, target_uid: u32) -> Option<(String, u64)> {
    let mut name = None;
    let mut uid_match = false;
    let mut rss_kb = None;

    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("Name:") {
            name = Some(rest.trim().to_string());
        } else if let Some(rest) = line.strip_prefix("Uid:") {
            uid_match = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<u32>().ok())
                == Some(target_uid);
        } else if let Some(rest) = line.strip_prefix("VmRSS:") {
            rss_kb = rest.split_whitespace().next()?.parse::<u64>().ok();
        }
    }

    if !uid_match {
        return None;
    }
    Some((name?, rss_kb?))
}

fn format_top(procs: &mut [(String, u64)]) -> String {
    procs.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    procs
        .iter()
        .take(5)
        .map(|(name, kb)| format!("{name}: {:.1} MiB", *kb as f64 / 1024.0))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_uid_and_filters_formats_top_five() {
        assert_eq!(parse_uid("Uid:\t1000\t1000\t1000\t1000\n"), Some(1000));
        assert_eq!(parse_uid("Name:\tsh\n"), None);

        let mine = "Name:\talpha\nUid:\t1000\t1000\nVmRSS:\t2048 kB\n";
        let other = "Name:\troot_proc\nUid:\t0\t0\nVmRSS:\t9999 kB\n";
        let no_rss = "Name:\tzombie\nUid:\t1000\t1000\n";

        assert_eq!(parse_proc(mine, 1000), Some(("alpha".into(), 2048)));
        assert_eq!(parse_proc(other, 1000), None);
        assert_eq!(parse_proc(no_rss, 1000), None);

        let mut list = vec![
            ("a".into(), 1024),
            ("b".into(), 6144),
            ("c".into(), 2048),
            ("d".into(), 5120),
            ("e".into(), 3072),
            ("f".into(), 4096),
        ];
        let out = format_top(&mut list);
        assert_eq!(
            out,
            "b: 6.0 MiB\nd: 5.0 MiB\nf: 4.0 MiB\ne: 3.0 MiB\nc: 2.0 MiB"
        );
        assert_eq!(format_top(&mut []), "");
    }
}
