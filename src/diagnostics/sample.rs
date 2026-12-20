use std::fs::File;
use std::io::Read;

use super::Sample;

const MAX_STAT_BYTES: u64 = 4 * 1024;
const MAX_MEMINFO_BYTES: u64 = 16 * 1024;
const MAX_PRESSURE_BYTES: u64 = 4 * 1024;

pub fn read(ms: u64) -> Sample {
    Sample {
        ms,
        cpu: read_bounded("/proc/stat", MAX_STAT_BYTES).and_then(|s| parse_cpu(&s)),
        ram: read_bounded("/proc/meminfo", MAX_MEMINFO_BYTES).and_then(|s| parse_meminfo(&s)),
        stalls: [
            read_pressure("/proc/pressure/cpu"),
            read_pressure("/proc/pressure/memory"),
            read_pressure("/proc/pressure/io"),
        ],
    }
}

fn read_pressure(path: &str) -> Option<u64> {
    read_bounded(path, MAX_PRESSURE_BYTES).and_then(|s| parse_psi_some_total(&s))
}

fn read_bounded(path: &str, max_bytes: u64) -> Option<String> {
    let file = File::open(path).ok()?;
    read_bounded_from(file, max_bytes)
}

fn read_bounded_from(reader: impl Read, max_bytes: u64) -> Option<String> {
    let mut buf = Vec::new();
    let n = reader.take(max_bytes).read_to_end(&mut buf).ok()?;
    if n == 0 {
        return None;
    }
    if u64::try_from(n).ok()? == max_bytes {
        let pos = buf.iter().rposition(|&b| b == b'\n')?;
        buf.truncate(pos + 1);
    }
    String::from_utf8(buf).ok()
}

fn parse_cpu(content: &str) -> Option<(u64, u64)> {
    let line = content.lines().next()?;
    let mut fields = line.split_whitespace();
    if fields.next()? != "cpu" {
        return None;
    }

    let mut vals = [0u64; 8];
    for slot in &mut vals {
        *slot = fields.next()?.parse().ok()?;
    }

    let idle = vals[3].checked_add(vals[4])?;
    let total = vals.iter().try_fold(0u64, |acc, &v| acc.checked_add(v))?;
    Some((idle, total))
}

fn parse_meminfo(content: &str) -> Option<(u64, u64)> {
    let mut total = None;
    let mut available = None;

    for line in content.lines() {
        let mut fields = line.split_whitespace();
        let Some(key) = fields.next() else {
            continue;
        };
        match key {
            "MemTotal:" => total = Some(parse_meminfo_kib(&mut fields)?),
            "MemAvailable:" => available = Some(parse_meminfo_kib(&mut fields)?),
            _ => {}
        }
        if total.is_some() && available.is_some() {
            break;
        }
    }

    let total = total.filter(|v| *v > 0)?;
    let available = available?;
    Some((total.checked_sub(available)?, total))
}

fn parse_meminfo_kib<'a>(fields: &mut impl Iterator<Item = &'a str>) -> Option<u64> {
    let val = fields.next()?.parse().ok()?;
    let unit = fields.next()?;
    if unit != "kB" || fields.next().is_some() {
        return None;
    }
    Some(val)
}

fn parse_psi_some_total(content: &str) -> Option<u64> {
    let line = content
        .lines()
        .find(|l| l.split_whitespace().next() == Some("some"))?;
    let mut total = None;
    for tok in line.split_whitespace().skip(1) {
        let Some(val) = tok.strip_prefix("total=") else {
            continue;
        };
        if total.is_some() {
            return None;
        }
        total = Some(val.parse().ok()?);
    }
    total
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    #[test]
    fn cpu_parses_first_eight_fields_and_sums_idle_iowait() {
        let stat = "cpu  10 20 30 40 50 60 70 80 900 1000\ncpu0 1 2 3 4 5 6 7 8 0 0\n";
        assert_eq!(parse_cpu(stat), Some((90, 360)));
    }

    #[test]
    fn cpu_rejects_malformed_inputs() {
        assert_eq!(parse_cpu(""), None);
        assert_eq!(parse_cpu("cpu0 1 2 3 4 5 6 7 8\n"), None);
        assert_eq!(parse_cpu("cpu 1 2 3 4 5 6 7\n"), None);
        assert_eq!(parse_cpu("cpu 1 2 3 x 5 6 7 8\n"), None);
        let overflow = format!("cpu {} 1 0 0 0 0 0 0\n", u64::MAX);
        assert_eq!(parse_cpu(&overflow), None);
    }

    #[test]
    fn meminfo_parses_used_and_total_kib() {
        let info = "\
MemTotal:       16384000 kB
MemFree:         2048000 kB
MemAvailable:    6144000 kB
";
        assert_eq!(parse_meminfo(info), Some((10_240_000, 16_384_000)));
    }

    #[test]
    fn meminfo_rejects_malformed_inputs() {
        assert_eq!(parse_meminfo("MemTotal: 1000 kB\n"), None);
        assert_eq!(parse_meminfo("MemAvailable: 500 kB\n"), None);
        assert_eq!(
            parse_meminfo("MemTotal: 1000 kB\nMemAvailable: 1200 kB\n"),
            None
        );
        assert_eq!(
            parse_meminfo("MemTotal: 1000 MB\nMemAvailable: 500 kB\n"),
            None
        );
        assert_eq!(
            parse_meminfo("MemTotal: 1000 kB extra\nMemAvailable: 500 kB\n"),
            None
        );
        assert_eq!(
            parse_meminfo("MemTotal: bad kB\nMemAvailable: 500 kB\n"),
            None
        );
    }

    #[test]
    fn pressure_parses_some_total() {
        let full_first = "\
full avg10=0.00 avg60=0.00 avg300=0.00 total=999
some avg10=1.23 avg60=0.45 avg300=0.10 total=42000
";
        assert_eq!(parse_psi_some_total(full_first), Some(42_000));
        assert_eq!(parse_psi_some_total("some total=0"), Some(0));
    }

    #[test]
    fn pressure_rejects_malformed_inputs() {
        assert_eq!(parse_psi_some_total(""), None);
        assert_eq!(parse_psi_some_total("full total=10\n"), None);
        assert_eq!(parse_psi_some_total("something total=10\n"), None);
        assert_eq!(parse_psi_some_total("some avg10=0.00\n"), None);
        assert_eq!(parse_psi_some_total("some total=abc\n"), None);
        assert_eq!(parse_psi_some_total("some total=1 total=2\n"), None);
        assert_eq!(
            parse_psi_some_total("some total=18446744073709551616\n"),
            None
        );
    }

    #[test]
    fn read_bounded_caps_and_handles_edge_cases() {
        let stat = "cpu 1 2 3 4 5 6 7 8\ncpu0 9 9 9 9 9 9 9 9\n";
        let capped = read_bounded_from(Cursor::new(stat), 25);
        assert_eq!(capped.as_deref(), Some("cpu 1 2 3 4 5 6 7 8\n"));
        assert_eq!(capped.as_deref().and_then(parse_cpu), Some((9, 36)));

        assert_eq!(
            read_bounded_from(Cursor::new("some total=123456789\n"), 16),
            None
        );
        assert_eq!(read_bounded_from(Cursor::new(""), 16), None);
        assert_eq!(
            read_bounded_from(Cursor::new("some total=7"), 16).as_deref(),
            Some("some total=7")
        );
        assert_eq!(
            read_bounded_from(Cursor::new([0xff, 0xfe].as_slice()), 16),
            None
        );
    }
}
