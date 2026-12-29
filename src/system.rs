use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

const KIB_PER_GIB: f64 = 1024.0 * 1024.0;
const CPU_SAMPLE_DELAY: Duration = Duration::from_millis(120);

pub fn ram() -> String {
    ram_from(fs::read_to_string("/proc/meminfo").ok().as_deref())
}
fn ram_from(data: Option<&str>) -> String {
    data.and_then(parse_meminfo).map_or_else(
        || "unavailable".to_string(),
        |(used_kib, total_kib)| {
            let available = (total_kib - used_kib) as f64 / KIB_PER_GIB;
            let total_gib = total_kib as f64 / KIB_PER_GIB;
            format!(
                "{available:.2} GiB available · {:.2} GiB used · {total_gib:.2} GiB total",
                used_kib as f64 / KIB_PER_GIB
            )
        },
    )
}

pub fn cpu() -> String {
    let Ok(first) = fs::read_to_string("/proc/stat") else {
        return "unavailable".to_string();
    };
    thread::sleep(CPU_SAMPLE_DELAY);
    let Ok(second) = fs::read_to_string("/proc/stat") else {
        return "unavailable".to_string();
    };
    compute_cpu_percent(&first, &second)
        .map_or_else(|| "unavailable".to_string(), |pct| format!("{pct:.1}%"))
}

pub fn battery() -> String {
    let Ok(entries) = fs::read_dir("/sys/class/power_supply") else {
        return "unavailable".to_string();
    };

    let mut paths: Vec<(String, PathBuf)> = entries
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let name = entry.file_name().to_string_lossy().into_owned();
            Some((name, entry.path()))
        })
        .collect();
    paths.sort_by(|a, b| a.0.cmp(&b.0));

    let items: Vec<String> = paths
        .into_iter()
        .filter_map(|(name, dir)| read_battery_dir(&name, &dir))
        .collect();

    if items.is_empty() {
        "none".to_string()
    } else {
        items.join(", ")
    }
}

pub fn sample_ram() -> Option<(u64, u64)> {
    parse_meminfo(&fs::read_to_string("/proc/meminfo").ok()?)
}
fn parse_meminfo(content: &str) -> Option<(u64, u64)> {
    let mut total_kib = None;
    let mut avail_kib = None;

    for line in content.lines() {
        let Some((key, rest)) = line.split_once(':') else {
            continue;
        };
        let mut fields = rest.split_whitespace();
        let value = fields
            .next()
            .and_then(|v| v.parse::<u64>().ok())
            .filter(|_| fields.next() == Some("kB") && fields.next().is_none());
        match key.trim() {
            "MemTotal" => total_kib = value,
            "MemAvailable" => avail_kib = value,
            _ => {}
        }
    }

    let total = total_kib?;
    let avail = avail_kib?;
    if total == 0 || avail > total {
        return None;
    }
    Some((total.saturating_sub(avail), total))
}

fn parse_cpu_times(content: &str) -> Option<(u64, u64)> {
    let line = content
        .lines()
        .find(|l| l.split_whitespace().next().is_some_and(|tok| tok == "cpu"))?;

    let mut vals = [0u64; 8];
    let mut count = 0usize;
    for (idx, tok) in line.split_whitespace().skip(1).take(8).enumerate() {
        vals[idx] = tok.parse::<u64>().ok()?;
        count += 1;
    }
    if count < 4 {
        return None;
    }

    let idle = vals[3].saturating_add(vals[4]);
    let total = vals.into_iter().fold(0u64, u64::saturating_add);
    Some((idle, total))
}

fn compute_cpu_percent(first: &str, second: &str) -> Option<f64> {
    let (idle1, total1) = parse_cpu_times(first)?;
    let (idle2, total2) = parse_cpu_times(second)?;

    let total_delta = total2.saturating_sub(total1);
    if total_delta == 0 {
        return None;
    }
    let idle_delta = idle2.checked_sub(idle1)?;
    let active_delta = total_delta.checked_sub(idle_delta)?;
    Some(((active_delta as f64 / total_delta as f64) * 100.0).clamp(0.0, 100.0))
}

fn read_trimmed(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn read_battery_dir(name: &str, dir: &Path) -> Option<String> {
    if read_trimmed(&dir.join("scope")).as_deref() == Some("Device") {
        return None;
    }
    let supply_type = read_trimmed(&dir.join("type"));
    let present = read_trimmed(&dir.join("present"));
    let capacity = read_trimmed(&dir.join("capacity"));
    let status = read_trimmed(&dir.join("status"));
    let (now, full, design) = ["energy", "charge"]
        .into_iter()
        .find_map(|unit| {
            Some((
                read_trimmed(&dir.join(format!("{unit}_now"))),
                Some(read_trimmed(&dir.join(format!("{unit}_full")))?),
                read_trimmed(&dir.join(format!("{unit}_full_design"))),
            ))
        })
        .unwrap_or_default();

    let mut entry = format_battery_entry(
        name,
        supply_type.as_deref(),
        present.as_deref(),
        capacity.as_deref(),
        status.as_deref(),
        now.as_deref(),
        full.as_deref(),
    )?;
    if let (Some(f), Some(d)) = (
        full.and_then(|v| v.parse::<u64>().ok()),
        design.and_then(|v| v.parse::<u64>().ok()),
    ) && d > 0
    {
        entry.push_str(&format!(" · health {:.1}%", 100. * f as f64 / d as f64));
    }
    Some(entry)
}

fn format_battery_entry(
    name: &str,
    supply_type: Option<&str>,
    present: Option<&str>,
    capacity: Option<&str>,
    status: Option<&str>,
    now: Option<&str>,
    full: Option<&str>,
) -> Option<String> {
    if !supply_type.is_some_and(|t| t.eq_ignore_ascii_case("battery")) {
        return None;
    }
    if present == Some("0") {
        return None;
    }

    let pct = capacity
        .and_then(|c| c.parse::<u64>().ok())
        .filter(|c| *c <= 100)
        .or_else(|| {
            let n = now?.parse::<u64>().ok()?;
            let f = full?.parse::<u64>().ok()?;
            if f == 0 || n > f {
                return None;
            }
            Some(((n as f64 / f as f64) * 100.0).round().clamp(0.0, 100.0) as u64)
        });

    match (pct, status) {
        (Some(p), Some(st)) => Some(format!("{name}: {p}% ({st})")),
        (Some(p), None) => Some(format!("{name}: {p}%")),
        (None, Some(st)) => Some(format!("{name}: {st}")),
        (None, None) => None,
    }
}

fn disk() -> String {
    let Some(kb) = std::process::Command::new("/usr/bin/df")
        .env_clear()
        .args(["-Pk", "--", "."])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|s| {
            s.lines()
                .nth(1)?
                .split_whitespace()
                .nth(3)?
                .parse::<u64>()
                .ok()
        })
    else {
        return "unavailable".into();
    };
    format!("{:.2} GiB available on .", kb as f64 / KIB_PER_GIB)
}
// Match read-only questions only. Keep instructions and unrelated text on the normal path.
pub fn lookup(q: &str, preview: bool, context: bool) -> Option<String> {
    let mut last = None;
    respond(q, preview, context, &mut last)
}
pub const TOOLS: [&str; 8] = [
    "ram",
    "cpu",
    "disk",
    "battery",
    "uptime",
    "network",
    "processes",
    "none",
];
const CLARIFY: &str =
    "Which reading do you want? Try RAM, CPU, disk, battery, uptime, network or processes.";
pub fn respond(
    q: &str,
    preview: bool,
    context: bool,
    last: &mut Option<&'static str>,
) -> Option<String> {
    let previous = last.take();
    let normalized = crate::intent::normalize(q);
    let mut key = normalized.as_str();
    if context
        && matches!(
            key,
            "what changed in this project"
                | "git status"
                | "what changed in my project"
                | "check repository"
                | "check git status"
        )
    {
        if preview {
            return Some(serde_json::json!({"local":"repository clarification"}).to_string());
        }
        return Some(repository_prompt(std::path::Path::new("/usr/bin/git")));
    }
    if matches!(
        key,
        "what is ram"
            | "what is memory"
            | "what is uptime"
            | "what is cpu"
            | "what is network"
            | "what is disk space"
            | "what is ram usage"
            | "what is cpu usage"
    ) {
        return None;
    }
    if matches!(
        key,
        "again"
            | "refresh"
            | "what about now"
            | "and now"
            | "what about total"
            | "and total"
            | "total"
            | "how much is free"
            | "what about available"
            | "and available"
    ) {
        match previous {
            Some(metric)
                if metric == "ram"
                    || matches!(key, "again" | "refresh" | "what about now" | "and now") =>
            {
                key = metric
            }
            _ => {
                return Some(if preview {
                    serde_json::json!({"local":"clarify"}).to_string()
                } else {
                    CLARIFY.into()
                });
            }
        }
    }
    let key = key.strip_prefix("please ").unwrap_or(key);
    let key = key
        .strip_prefix("show me ")
        .or_else(|| key.strip_prefix("show "))
        .or_else(|| key.strip_prefix("what about "))
        .or_else(|| key.strip_prefix("what is "))
        .or_else(|| key.strip_prefix("what's "))
        .unwrap_or(key);
    let key = key.strip_prefix("my ").unwrap_or(key);
    let key = key
        .strip_suffix(" right now")
        .or_else(|| key.strip_suffix(" now"))
        .unwrap_or(key);
    if context
        && matches!(
            key,
            "why is my laptop slow"
                | "why is my computer slow"
                | "why is my pc slow"
                | "slow pc"
                | "pc is slow"
                | "laptop is slow"
                | "computer is slow"
                | "lagging"
                | "laptop is lagging"
                | "pc is lagging"
                | "why is my laptop lagging"
                | "why is my pc lagging"
                | "using my cpu"
                | "consuming my cpu"
                | "using the most cpu"
                | "using cpu"
                | "cpu hogs"
                | "recheck cpu"
        )
    {
        if preview {
            return Some(serde_json::json!({"local":"slow system"}).to_string());
        }
        return Some(crate::diagnostics::run());
    }
    let (metric, label, read): (&str, &str, fn() -> String) = match key {
        _ if crate::intent::ram_question(key) => ("ram", "RAM", ram),
        "cpu" | "cpu usage" | "current cpu usage" | "cpu load" => ("cpu", "CPU", cpu),
        "disk"
        | "how much space is left"
        | "how much storage do i have left"
        | "disk space"
        | "free disk space"
        | "how much disk space is available" => ("disk", "Disk", disk),
        "battery"
        | "how much battery is left"
        | "battery status"
        | "battery health"
        | "battery level"
        | "battery percentage" => ("battery", "Battery", battery),
        "uptime"
        | "system uptime"
        | "how long has my laptop been on"
        | "how long since the last reboot"
        | "how long has my laptop been running"
        | "how long has my computer been running" => ("uptime", "Uptime", crate::readings::uptime),
        "network"
        | "how many bytes have been received and sent"
        | "how many bytes have i sent and received"
        | "how much data have i downloaded"
        | "network usage"
        | "network traffic"
        | "network stats" => ("network", "Network counters", crate::readings::network),
        "processes" | "process count" | "how many processes are running" | "running processes" => {
            ("processes", "Visible processes", crate::readings::processes)
        }
        "stats" | "/stats" => {
            return Some(if preview {
                serde_json::json!({"local":"stats"}).to_string()
            } else {
                [
                    "ram",
                    "cpu",
                    "disk",
                    "battery",
                    "uptime",
                    "network",
                    "processes",
                ]
                .map(|q| lookup(q, false, context).unwrap())
                .join("\n")
            });
        }
        _ => return None,
    };
    *last = Some(metric);
    Some(if preview {
        serde_json::json!({"local":label}).to_string()
    } else {
        format!("{label} {}", read())
    })
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_meminfo_or_returns_none_on_missing() {
        for bad in ["-1 kB", "3 MB", "18446744073709551616 kB", "999 kB"] {
            assert_eq!(
                parse_meminfo(&format!("MemTotal: 100 kB\nMemAvailable: {bad}")),
                None
            );
        }
        assert_eq!(
            ram_from(Some("MemTotal: 8388608 kB\nMemAvailable: 4194304 kB")),
            "4.00 GiB available · 4.00 GiB used · 8.00 GiB total"
        );
        assert_eq!(
            ram_from(Some("MemTotal: 8388608 kB\nMemAvailable: 0 kB")),
            "0.00 GiB available · 8.00 GiB used · 8.00 GiB total"
        );
        let sample = "MemTotal:       16777216 kB\nMemFree:         2097152 kB\nMemAvailable:   12582912 kB\n";
        assert_eq!(parse_meminfo(sample), Some((4_194_304, 16_777_216)));
        assert_eq!(parse_meminfo("MemTotal: 0 kB\nMemAvailable: 0 kB\n"), None);
        assert_eq!(parse_meminfo("MemTotal: 1024 kB\n"), None);
        assert_eq!(parse_meminfo("garbage"), None);
    }

    #[test]
    fn computes_cpu_usage_safely() {
        let s1 = "cpu  100 0 50 850 0 0 0 0 0 0\ncpu0 50 0 25 425 0 0 0 0\n";
        let s2 = "cpu  130 0 70 900 0 0 0 0 0 0\ncpu0 65 0 35 450 0 0 0 0\n";
        let pct = compute_cpu_percent(s1, s2).expect("valid cpu delta");
        assert!((pct - 50.0).abs() < 0.01);

        assert_eq!(compute_cpu_percent(s1, s1), None);
        assert_eq!(parse_cpu_times("cpu 10 20"), None);
        assert_eq!(parse_cpu_times("intr 1 2 3 4"), None);
    }

    #[test]
    fn formats_battery_entries_and_ignores_non_batteries() {
        assert_eq!(
            format_battery_entry("AC", Some("Mains"), None, None, Some("Online"), None, None),
            None
        );
        assert_eq!(
            format_battery_entry(
                "BAT0",
                Some("Battery"),
                Some("0"),
                Some("50"),
                Some("Unknown"),
                None,
                None
            ),
            None
        );
        assert_eq!(
            format_battery_entry(
                "BAT0",
                Some("Battery"),
                Some("1"),
                Some("84"),
                Some("Discharging"),
                None,
                None
            ),
            Some("BAT0: 84% (Discharging)".to_string())
        );
        assert_eq!(
            format_battery_entry(
                "BAT1",
                Some("Battery"),
                None,
                None,
                Some("Charging"),
                Some("250"),
                Some("500")
            ),
            Some("BAT1: 50% (Charging)".to_string())
        );
        assert_eq!(
            format_battery_entry("BAT2", Some("Battery"), None, None, None, None, None),
            None
        );
    }
}

fn repository_prompt(git: &std::path::Path) -> String {
    let supported = std::process::Command::new(git)
        .env_clear()
        .arg("--version")
        .output()
        .ok()
        .filter(|v| v.status.success())
        .and_then(|v| String::from_utf8(v.stdout).ok())
        .is_some_and(|s| {
            s.strip_prefix("git version ")
                .and_then(|v| v.split('.').next()?.parse::<u32>().ok())
                .is_some_and(|v| v >= 2)
        });
    if !supported {
        return "Git is missing or unsupported. No repository inspected.".into();
    }
    "Which repository should I inspect? Specify its folder. No repository inspected yet.".into()
}
#[test]
fn rejects_missing_and_wrong_git() {
    for path in ["/nonexistent/git", "/usr/bin/false"] {
        assert!(repository_prompt(std::path::Path::new(path)).contains("unsupported"));
    }
}
