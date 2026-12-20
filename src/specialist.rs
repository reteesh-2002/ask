use crate::{clean, settings};
use std::{
    io::{Read, Write},
    process::{Command, Stdio},
    thread,
    time::Duration,
};
// Match the instruction only. Selected content never chooses a tool.
pub fn instruction(q: &str) -> Option<&'static str> {
    let lower = q
        .trim()
        .trim_end_matches(['.', '!', '?'])
        .to_ascii_lowercase();
    let request = lower
        .strip_prefix("can you ")
        .or_else(|| lower.strip_prefix("could you "))
        .unwrap_or(&lower);
    match request.strip_prefix("please ").unwrap_or(request) {
        "grammar"
        | "check grammar"
        | "check my grammar"
        | "fix grammar"
        | "fix the grammar"
        | "fix my grammar"
        | "correct the grammar"
        | "correct grammar" => Some("Grammar"),
        "english to hindi"
        | "en-hi"
        | "translate english to hindi"
        | "translate this from english to hindi" => Some("English to Hindi"),
        "hindi to english"
        | "hi-en"
        | "translate hindi to english"
        | "translate this from hindi to english" => Some("Hindi to English"),
        "rewrite" | "rewrite this" | "rewrite this text" => Some("Rewrite"),
        "summarize" | "summarize this" | "summarize this text" => Some("Summarize"),
        "translate this to hindi" | "translate this into hindi" | "translate to hindi" => {
            Some("Translate to Hindi")
        }
        "translate this to english" | "translate this into english" | "translate to english" => {
            Some("Translate to English")
        }
        _ => None,
    }
}
pub fn action(q: &str) -> Option<&'static str> {
    match q {
        "Grammar" => Some("grammar"),
        "English to Hindi" => Some("en-hi"),
        "Hindi to English" => Some("hi-en"),
        _ => None,
    }
}
pub fn run(mode: &str, bytes: Vec<u8>) -> Result<(), String> {
    let guard = settings::load()?;
    let check = || {
        settings::check(
            guard,
            if guard == settings::Thermal::Off {
                None
            } else {
                settings::temperature()
            },
        )
    };
    check()?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = if exe.starts_with(root.join("target")) {
        root.join("specialists/target/release/ask-specialist")
    } else {
        exe.with_file_name("ask-specialist")
    };
    let mut child = Command::new(path)
        .arg(mode)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Build ASK specialists first. {e}"))?;
    let mut input = child.stdin.take().unwrap();
    let writer = thread::spawn(move || input.write_all(&bytes));
    let out = child.stdout.take().unwrap();
    let reader = thread::spawn(move || {
        let mut buf = String::new();
        out.take(8388609).read_to_string(&mut buf).map(|_| buf)
    });
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) => {
                if let Err(e) = check() {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(e);
                }
                thread::sleep(Duration::from_millis(35))
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(e.to_string());
            }
        }
    };
    if !status.success() {
        return Err(
            "Local specialist failed. Check the installed files or choose a shorter selection."
                .into(),
        );
    }
    writer
        .join()
        .map_err(|_| "Input delivery failed")?
        .map_err(|e| e.to_string())?;
    let result = reader
        .join()
        .map_err(|_| "Output reader failed")?
        .map_err(|e| e.to_string())?;
    if result.len() > 8388608 || result.trim().is_empty() {
        return Err("Invalid specialist output".into());
    }
    println!("{}", clean(result.trim_end()));
    eprintln!(
        "{}",
        if mode == "grammar" {
            "Harper · English suggestions only · no edits"
        } else {
            "OPUS-MT · check names, times and numbers before use"
        }
    );
    Ok(())
}
