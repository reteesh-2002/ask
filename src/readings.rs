use std::fs;

const UNAVAILABLE: &str = "unavailable";

pub fn uptime() -> String {
    fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|raw| parse_uptime(&raw))
        .unwrap_or_else(|| UNAVAILABLE.to_string())
}

pub fn network() -> String {
    fs::read_to_string("/proc/net/dev")
        .ok()
        .and_then(|raw| parse_network(&raw))
        .unwrap_or_else(|| UNAVAILABLE.to_string())
}

pub fn processes() -> String {
    let Ok(entries) = fs::read_dir("/proc") else {
        return UNAVAILABLE.to_string();
    };
    let count = count_proc_entries(entries.filter_map(|entry| {
        let entry = entry.ok()?;
        let is_dir = entry.file_type().ok()?.is_dir();
        let name = entry.file_name().into_string().ok()?;
        Some((name, is_dir))
    }));
    count.to_string()
}

fn parse_uptime(raw: &str) -> Option<String> {
    let secs: f64 = raw.split_whitespace().next()?.parse().ok()?;
    if !secs.is_finite() || secs < 0.0 || secs >= u64::MAX as f64 {
        return None;
    }
    let total = secs as u64;
    let d = total / 86_400;
    let h = (total % 86_400) / 3_600;
    let m = (total % 3_600) / 60;
    let s = total % 60;
    Some(if d > 0 {
        format!("{d}d {h}h {m}m")
    } else if h > 0 {
        format!("{h}h {m}m")
    } else if m > 0 {
        format!("{m}m {s}s")
    } else {
        format!("{s}s")
    })
}

fn parse_network(raw: &str) -> Option<String> {
    let (mut rx_total, mut tx_total, mut found) = (0u64, 0u64, false);
    for line in raw.lines().skip(2) {
        let (iface, stats) = line.split_once(':')?;
        if iface.trim() == "lo" {
            continue;
        }
        let mut cols = stats.split_whitespace();
        rx_total = rx_total.checked_add(cols.next()?.parse().ok()?)?;
        tx_total = tx_total.checked_add(cols.nth(7)?.parse().ok()?)?;
        found = true;
    }
    found.then(|| format!("RX {} / TX {}", fmt_bytes(rx_total), fmt_bytes(tx_total)))
}

fn fmt_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut val = bytes as f64;
    let mut idx = 0;
    while val >= 1024.0 && idx + 1 < UNITS.len() {
        val /= 1024.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{bytes} B")
    } else {
        format!("{val:.1} {}", UNITS[idx])
    }
}

fn count_proc_entries<I, S>(entries: I) -> usize
where
    I: IntoIterator<Item = (S, bool)>,
    S: AsRef<str>,
{
    entries
        .into_iter()
        .filter(|(name, is_dir)| {
            let s = name.as_ref();
            *is_dir && !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uptime_parser() {
        assert_eq!(
            parse_uptime("90061.45 120.0\n").as_deref(),
            Some("1d 1h 1m")
        );
        assert_eq!(parse_uptime("3720.0 10.0").as_deref(), Some("1h 2m"));
        assert_eq!(parse_uptime("45.9 10.0").as_deref(), Some("45s"));
        assert_eq!(parse_uptime("-1.0 0.0"), None);
        assert_eq!(parse_uptime(""), None);
    }

    #[test]
    fn network_parser_excludes_loopback() {
        let sample = "\
Inter-|   Receive                                                |  Transmit
 face |bytes    packets errs drop fifo frame compressed multicast|bytes    packets errs drop fifo colls carrier compressed
    lo: 999999   10    0    0    0     0          0         0   999999   10    0    0    0     0       0          0
  eth0: 1024     10    0    0    0     0          0         0     2048   10    0    0    0     0       0          0
 wlan0: 1024     10    0    0    0     0          0         0     1024   10    0    0    0     0       0          0
";
        assert_eq!(
            parse_network(sample).as_deref(),
            Some("RX 2.0 KiB / TX 3.0 KiB")
        );
        assert_eq!(
            parse_network("h1\nh2\n lo: 1 0 0 0 0 0 0 0 2 0 0 0 0 0 0 0\n"),
            None
        );
    }

    #[test]
    fn proc_counter_numeric_dirs_only() {
        let items = [
            ("1", true),
            ("42", true),
            ("100", false),
            ("self", true),
            ("12a", true),
            ("", true),
        ];
        assert_eq!(count_proc_entries(items), 2);
    }
}
