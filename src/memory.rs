// src/memory.rs
use std::fs;
use std::path::Path;

pub fn top() -> String {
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
    format!(
        "Your five largest visible processes by RSS (shared pages can overlap)\n{}",
        format_top(&mut procs)
    )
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
