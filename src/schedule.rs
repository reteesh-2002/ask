pub fn minute(s: &str) -> Option<u16> {
    let b = s.as_bytes();
    if b.len() != 5 || b[2] != b':' || !b[..2].iter().chain(&b[3..]).all(u8::is_ascii_digit) {
        return None;
    }
    let h = ((b[0] - b'0') * 10 + (b[1] - b'0')) as u16;
    let m = ((b[3] - b'0') * 10 + (b[4] - b'0')) as u16;
    (h < 24 && m < 60).then_some(h * 60 + m)
}

pub fn due(now: u16, day: u32, at: u16, last: Option<u32>, enabled: bool) -> bool {
    enabled && now < 1440 && now == at && last.is_none_or(|d| day > d)
}

use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, IsTerminal},
    os::unix::fs::{DirBuilderExt, MetadataExt},
    path::PathBuf,
};
const HELP: &str = "tasks list | preview ram 18:00 | add ram 18:00 | enable ram | pause ram | run ram | delete ram | watch. Reports: ram, disk, battery.";
fn clock() -> Result<(u32, u16, String), String> {
    let date = std::process::Command::new("/usr/bin/date")
        .arg("+%Y%m%d %H:%M %Z")
        .output()
        .map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&date.stdout);
    let mut fields = text.split_whitespace();
    let day = fields
        .next()
        .and_then(|s| s.parse::<u32>().ok())
        .ok_or("Local date unavailable")?;
    let now = fields
        .next()
        .and_then(minute)
        .ok_or("Local time unavailable")?;
    Ok((day, now, fields.next().unwrap_or("local").into()))
}
fn home() -> Result<PathBuf, String> {
    let settings = crate::settings::path()?;
    let root = settings
        .parent()
        .and_then(|p| p.parent())
        .ok_or("Missing config directory")?;
    if !root.is_absolute() || fs::canonicalize(root).ok().as_deref() != Some(root) {
        return Err("Require an existing real config directory".into());
    }
    Ok(root.join("ask-schedules"))
}
fn valid(name: &str) -> bool {
    matches!(name, "ram" | "disk" | "battery")
}
fn store(dir: &std::path::Path, jobs: &Value) -> Result<(), String> {
    crate::preferences::save(&dir.join("daily.json"), &jobs.to_string())
}
fn load(dir: &std::path::Path) -> Result<Value, String> {
    let path = dir.join("daily.json");
    let bad = "Invalid schedule file";
    let m = match path.symlink_metadata() {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(json!({})),
        Err(e) => return Err(e.to_string()),
    };
    if !m.is_file() || m.nlink() != 1 || m.len() > 4096 || m.mode() & 0o077 != 0 {
        return Err(bad.into());
    }
    let jobs: Value =
        serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?).map_err(|_| bad)?;
    for (name, j) in jobs.as_object().ok_or(bad)? {
        if !valid(name)
            || !j["enabled"].is_boolean()
            || j["time"].as_str().and_then(minute).is_none()
            || j["last"].as_u64().is_none_or(|v| v > 99991231)
        {
            return Err(bad.into());
        }
    }
    Ok(jobs)
}
fn report(name: &str) -> String {
    crate::system::lookup(name, false, false).unwrap_or_else(|| "Unavailable".into())
}
fn tick(dir: &std::path::Path, jobs: &mut Value, day: u32, now: u16) -> Result<(), String> {
    for name in ["ram", "disk", "battery"] {
        let j = &jobs[name];
        if let Some(at) = j["time"].as_str().and_then(minute)
            && due(
                now,
                day,
                at,
                j["last"].as_u64().map(|d| d as u32),
                j["enabled"] == true,
            )
        {
            jobs[name]["last"] = json!(day);
            jobs[name]["state"] = json!("interrupted");
            store(dir, jobs)?;
            let result = report(name);
            println!("{day} · {}", crate::clean(&result));
            jobs[name]["state"] = json!(if result.contains("unavailable") {
                "unavailable"
            } else {
                "reported"
            });
            store(dir, jobs)?;
        }
    }
    Ok(())
}
pub fn command(text: &str, input: &mut (impl BufRead + IsTerminal)) -> Result<String, String> {
    let words = text.split_whitespace().collect::<Vec<_>>();
    let (_, now, zone) = clock()?;
    let preview = |name: &str, time: &str| -> Result<String, String> {
        let at = minute(time).ok_or(HELP)?;
        if !valid(name) {
            return Err(HELP.into());
        }
        Ok(format!(
            "Daily {name} at {time} {zone} · next {} · local terminal only while ask tasks watch runs",
            if at >= now { "today" } else { "tomorrow" }
        ))
    };
    if let ["preview", name, time] = words.as_slice() {
        return preview(name, time);
    }
    if words == ["watch"] {
        return Err("Run ask tasks watch in a separate terminal. Ctrl+C stops it.".into());
    }
    if let ["run", name] = words.as_slice()
        && valid(name)
    {
        return Ok(report(name));
    }
    let dir = home()?;
    if !dir.exists() && (words.is_empty() || words == ["list"]) {
        return Ok(format!("No schedules. {HELP}"));
    }
    match fs::DirBuilder::new().mode(0o700).create(&dir) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e.to_string()),
    }
    let meta = dir.symlink_metadata().map_err(|e| e.to_string())?;
    if !meta.is_dir() || meta.mode() & 0o077 != 0 || meta.uid() != crate::preferences::euid()? {
        return Err("Unsafe schedule directory".into());
    }
    let lock = fs::File::open(&dir).map_err(|e| e.to_string())?;
    lock.try_lock().map_err(|_| "Scheduler busy. Try again.")?;
    let mut jobs = load(&dir)?;
    let confirm = |input: &mut dyn BufRead, msg: &str| -> Result<(), String> {
        eprint!("{}? [y/N] ", crate::clean(msg));
        let mut line = String::new();
        input.read_line(&mut line).map_err(|e| e.to_string())?;
        if line.trim() == "y" {
            Ok(())
        } else {
            Err("Cancelled".into())
        }
    };
    match words.as_slice() {
        [] | ["list"] => {
            let mut lines = Vec::new();
            for (name, j) in jobs.as_object().unwrap() {
                lines.push(format!(
                    "{} · {} {zone} · {} · last {} {}",
                    name,
                    j["time"].as_str().unwrap(),
                    if j["enabled"] == true {
                        "enabled"
                    } else {
                        "paused"
                    },
                    j["last"],
                    j["state"].as_str().unwrap_or("never")
                ))
            }
            return Ok(if lines.is_empty() {
                format!("No schedules. {HELP}")
            } else {
                lines.join("\n")
            });
        }

        ["add", name, time] if valid(name) && jobs.get(name).is_none() => {
            let msg = preview(name, time)?;
            if !input.is_terminal() || !std::io::stderr().is_terminal() {
                return Err("Interactive confirmation required".into());
            }
            lock.unlock().map_err(|e| e.to_string())?;
            confirm(input, &msg)?;
            lock.try_lock().map_err(|_| "Scheduler busy")?;
            if load(&dir)? != jobs {
                return Err("Schedule changed. Review again.".into());
            }
            jobs[name] = json!({"enabled":true,"last":0,"time":time,"state":"never"});
        }
        [op, name] if valid(name) && jobs.get(name).is_some() => match *op {
            "cancel" | "pause" => jobs[name]["enabled"] = json!(false),
            "enable" | "delete" => {
                if !input.is_terminal() || !std::io::stderr().is_terminal() {
                    return Err("Interactive confirmation required".into());
                }
                let msg = preview(name, jobs[name]["time"].as_str().unwrap())?;
                lock.unlock().map_err(|e| e.to_string())?;
                confirm(input, &format!("{op} · {msg}"))?;
                lock.try_lock().map_err(|_| "Scheduler busy")?;
                if load(&dir)? != jobs {
                    return Err("Schedule changed. Review again.".into());
                }
                if *op == "delete" {
                    jobs.as_object_mut().unwrap().remove(*name);
                } else {
                    jobs[name]["enabled"] = json!(true)
                }
            }
            _ => return Err(HELP.into()),
        },
        _ => return Err(HELP.into()),
    }
    store(&dir, &jobs)?;
    Ok("Schedule updated. Use tasks list to review.".into())
}
pub fn watch() -> Result<(), String> {
    let dir = home()?;
    if !dir.is_dir()
        || dir.is_symlink()
        || dir.metadata().map_err(|e| e.to_string())?.mode() & 0o077 != 0
        || dir.metadata().map_err(|e| e.to_string())?.uid() != crate::preferences::euid()?
    {
        return Err("Create a schedule first.".into());
    }
    let lock = fs::File::open(&dir).map_err(|e| e.to_string())?;
    use std::os::unix::fs::OpenOptionsExt;
    let worker = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(0x20000 | 0x800)
        .open(dir.join("worker.lock"))
        .map_err(|e| e.to_string())?;
    worker
        .try_lock()
        .map_err(|_| "A foreground worker is already active.")?;
    println!("Watching local daily reports. Ctrl+C stops this foreground worker.");
    loop {
        if lock.try_lock().is_ok() {
            let mut jobs = load(&dir)?;
            let (day, now, _) = clock()?;
            tick(&dir, &mut jobs, day, now)?;
            lock.unlock().map_err(|e| e.to_string())?;
        }
        std::thread::sleep(std::time::Duration::from_secs(2))
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_minute() {
        assert_eq!(minute("00:00"), Some(0));
        assert_eq!(minute("23:59"), Some(1439));
        for s in ["9:00", "24:00", "12:60", "12:0a", "12:00 ", "12-00"] {
            assert_eq!(minute(s), None);
        }
    }

    #[test]
    fn simulated_schedules() {
        let ats: Vec<u16> = (0..20)
            .map(|i| minute(&format!("{:02}:{:02}", (i * 7) % 24, (i * 13) % 60)).unwrap())
            .collect();
        let (mut last, mut runs) = ([None; 20], [0u32; 20]);
        for (day, skip_even) in [(20260101, true), (20260102, false)] {
            for m in 0..1440u16 {
                for i in 0..20 {
                    if skip_even && i % 2 == 0 && m == ats[i] {
                        continue;
                    }
                    for _ in 0..2 {
                        if due(m, day, ats[i], last[i], i < 16) {
                            runs[i] += 1;
                            last[i] = Some(day);
                        }
                    }
                }
            }
        }
        for i in 0..20 {
            assert!(!due(ats[i], 20260101, ats[i], last[i], i < 16));
            let want = if i >= 16 {
                0
            } else if i % 2 == 0 {
                1
            } else {
                2
            };
            assert_eq!(runs[i], want);
        }
        assert!(!due(1440, 20260103, 1440, None, true));
    }
}
