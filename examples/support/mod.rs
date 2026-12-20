use std::fs;
pub fn field(s: &str, k: &str) -> u64 {
    s.lines()
        .find(|l| l.starts_with(k))
        .and_then(|l| l.split_whitespace().nth(1)?.parse().ok())
        .unwrap_or_default()
}
pub fn sample() -> [u64; 5] {
    let mem = fs::read_to_string("/proc/meminfo").unwrap();
    let cpu = fs::read_to_string("/proc/stat")
        .unwrap()
        .lines()
        .next()
        .unwrap()
        .split_whitespace()
        .skip(1)
        .take(8)
        .map(|s| s.parse::<u64>().unwrap())
        .collect::<Vec<_>>();
    let temp = fs::read_dir("/sys/class/thermal")
        .unwrap()
        .flatten()
        .find_map(|e| {
            if fs::read_to_string(e.path().join("type")).ok()?.trim() != "x86_pkg_temp" {
                return None;
            }
            fs::read_to_string(e.path().join("temp"))
                .ok()?
                .trim()
                .parse()
                .ok()
        })
        .unwrap_or(0);
    [
        field(&mem, "MemAvailable:"),
        field(&mem, "SwapFree:"),
        cpu.iter().sum(),
        cpu[3] + cpu[4],
        temp,
    ]
}
