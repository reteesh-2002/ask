use std::{env, fs, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Thermal {
    Off,
    Monitor,
    Stop(u32),
}
pub(crate) fn path() -> Result<PathBuf, String> {
    let root = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .ok_or("Missing config directory")?;
    Ok(root.join("ask/thermal"))
}
fn parse(s: &str) -> Result<Thermal, String> {
    match s.trim() {
        "off" => Ok(Thermal::Off),
        "monitor" => Ok(Thermal::Monitor),
        s => s
            .parse::<u32>()
            .ok()
            .filter(|n| (40..=99).contains(n))
            .map(Thermal::Stop)
            .ok_or("Use ask settings thermal off | monitor | <40-99 degrees C>".into()),
    }
}
pub fn load() -> Result<Thermal, String> {
    match fs::read_to_string(path()?) {
        Ok(v) => parse(&v),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Thermal::Off),
        Err(e) => Err(e.to_string()),
    }
}
pub const DEFAULT: &str = "qwen3:0.6b";
pub(crate) fn validate_model(value: &str) -> Result<&str, String> {
    if value.is_empty()
        || value.len() > 200
        || value.to_ascii_lowercase().contains("cloud")
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-_/:".contains(&b))
    {
        return Err("Expected local model name".into());
    }
    Ok(value)
}
pub fn model() -> Result<String, String> {
    match fs::read_to_string(path()?.with_file_name("model")) {
        Ok(v) => Ok(validate_model(v.trim())?.to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(DEFAULT.into()),
        Err(e) => Err(e.to_string()),
    }
}
fn saved(key: &str, fallback: &str) -> Result<String, String> {
    match fs::read_to_string(path()?.with_file_name(key)) {
        Ok(s) => Ok(s.trim().into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(fallback.into()),
        Err(e) => Err(e.to_string()),
    }
}
fn threads(s: &str) -> Result<usize, String> {
    let max = std::thread::available_parallelism().map_or(1, usize::from);
    if s == "auto" {
        return Ok(2.min(max));
    }
    s.parse()
        .ok()
        .filter(|n| (1..=max).contains(n))
        .ok_or_else(|| format!("Choose auto or 1–{max} threads"))
}
fn low(s: &str) -> Result<bool, String> {
    match s {
        "low" => Ok(true),
        "balanced" => Ok(false),
        _ => Err("Choose low or balanced".into()),
    }
}
pub fn resources(profile: Option<String>, count: Option<String>) -> Result<(bool, usize), String> {
    let small = low(&match profile {
        Some(p) => p,
        None => saved("profile", "balanced")?,
    })?;
    let n = threads(&match count {
        Some(c) => c,
        None => saved("threads", "auto")?,
    })?;
    Ok((small, if small { 1 } else { n }))
}
pub fn command(args: &[String]) -> Result<(), String> {
    match args {
        [key] if key == "menu" => return menu(),
        [] => {}
        [key, value]
            if matches!(
                key.as_str(),
                "thermal" | "model" | "profile" | "threads" | "tray"
            ) =>
        {
            match key.as_str() {
                "tray" => {
                    if !matches!(value.as_str(), "on" | "off") {
                        return Err("Choose tray on or off".into());
                    }
                }
                "thermal" => {
                    parse(value)?;
                }
                "profile" => {
                    low(value)?;
                }
                "threads" => {
                    threads(value)?;
                }
                _ => {
                    validate_model(value)?;
                    if !matches!(value.as_str(), "qwen3:0.6b" | "qwen3:1.7b") {
                        crate::installed(value)?;
                    }
                }
            }
            let f = path()?.with_file_name(key);
            fs::create_dir_all(f.parent().unwrap()).map_err(|e| e.to_string())?;
            let tmp = f.with_extension(std::process::id().to_string());
            fs::File::create_new(&tmp)
                .and_then(|mut file| std::io::Write::write_all(&mut file, value.as_bytes()))
                .and_then(|_| fs::rename(tmp, f))
                .map_err(|e| e.to_string())?;
        }
        _ => {
            return Err(
                "Usage: ask settings [tray on|off | profile low|balanced | threads auto|N | thermal off|monitor|<°C> | model NAME]"
                    .into(),
            );
        }
    }
    let (small, n) = resources(None, None)?;
    use std::io::Write;
    let mut out = Vec::new();
    writeln!(&mut out,
        "Profile: {} · CPU threads: {n} (saved: {})\n  ask settings profile low|balanced\n  ask settings threads auto|N",
        if small { "low" } else { "balanced" },
        saved("threads", "auto")?
    ).expect("writing to Vec");
    writeln!(
        &mut out,
        "Default model: {}\n  ask settings model NAME",
        model()?
    )
    .expect("writing to Vec");
    writeln!(
        &mut out,
        "System tray: {}\n  ask settings tray on|off",
        saved("tray", "on")?
    )
    .unwrap();
    let mode = load()?;
    writeln!(&mut out,
        "Thermal: {}\n  ask settings thermal off      Disable checks (default)\n  ask settings thermal monitor  Show CPU temperature\n  ask settings thermal 90       Example: cancel this request at 90°C",
        match mode {
            Thermal::Off => "off".into(),
            Thermal::Monitor => "monitor".into(),
            Thermal::Stop(t) => format!("cancel at {t}°C"),
        }
    ).expect("writing to Vec");
    if mode != Thermal::Off {
        writeln!(&mut out, "{}", check(Thermal::Monitor, temperature())?).expect("writing to Vec");
    }
    match std::io::stdout().write_all(&out) {
        Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => return Err(e.to_string()),
        _ => {}
    }
    Ok(())
}
pub fn temperature() -> Option<u32> {
    fs::read_dir("/sys/class/hwmon")
        .ok()?
        .flatten()
        .flat_map(|d| fs::read_dir(d.path()).into_iter().flatten().flatten())
        .filter_map(|e| {
            let p = e.path();
            let name = p.file_name()?.to_str()?.strip_suffix("_label")?;
            if !name.starts_with("temp") {
                return None;
            }
            let label = fs::read_to_string(&p).ok()?;
            if !label.starts_with("Package id ") && label.trim() != "Tctl" {
                return None;
            }
            fs::read_to_string(p.with_file_name(format!("{name}_input")))
                .ok()?
                .trim()
                .parse::<u32>()
                .ok()
        })
        .max()
}
pub fn check(mode: Thermal, temp: Option<u32>) -> Result<String, String> {
    match (mode, temp) {
        (Thermal::Off, _) => Ok(String::new()),
        (Thermal::Stop(_), None) => {
            Err("CPU sensor unavailable. Thermal guard blocked the request.".into())
        }
        (Thermal::Stop(limit), Some(t)) if t >= limit * 1000 => Err(format!(
            "CPU {:.1}°C reached {limit}°C. Request blocked or cancelled.",
            t as f32 / 1000.
        )),
        (_, Some(t)) => Ok(format!("CPU {:.1}°C", t as f32 / 1000.)),
        _ => Ok("CPU temperature unavailable".into()),
    }
}
#[test]
fn limits() {
    assert!(check(Thermal::Stop(90), Some(90000)).is_err());
    assert!(check(Thermal::Stop(90), None).is_err());
    assert!(check(Thermal::Monitor, Some(99000)).is_ok());
    assert!(parse("0").is_err());
}
fn menu() -> Result<(), String> {
    use std::io::{IsTerminal, stdin, stdout};
    if !stdin().is_terminal() || !stdout().is_terminal() {
        return Err("Interactive terminal required. Use ask settings to list options.".into());
    }
    let read = || -> Result<String, String> {
        let mut s = String::new();
        stdin().read_line(&mut s).map_err(|e| e.to_string())?;
        Ok(s.trim().to_owned())
    };
    command(&[])?;
    println!(
        "1 Model   2 Profile   3 Threads   4 Thermal   5 Chat style   6 System tray   Enter to cancel"
    );
    let choice = read()?;
    let (key, values) = match choice.as_str() {
        "1" => ("model", crate::local_models(&crate::tags()?)?.join(" | ")),
        "2" => ("profile", "low | balanced".into()),
        "3" => ("threads", "auto | thread count".into()),
        "4" => ("thermal", "off | monitor | temperature limit 40–99".into()),
        "6" => ("tray", "on | off".into()),
        "5" => {
            println!(
                "{}",
                crate::clean(&crate::preferences::command("/memory", false)?)
            );
            ("style", "concise | technical | detailed".into())
        }
        _ => return Ok(()),
    };
    println!("Choose {key} · {}", crate::clean(&values));
    let value = read()?;
    if value.is_empty() || value.contains(char::is_control) {
        return Ok(());
    }
    println!("Save global {key} = {}? [y/N]", crate::clean(&value));
    if read()? != "y" {
        return Ok(());
    }
    if key == "style" {
        println!(
            "{}",
            crate::preferences::command(&format!("/remember global style {value}"), false)?
        );
        return Ok(());
    }
    command(&[key.into(), value])
}
