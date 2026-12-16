use super::{
    clean,
    settings::{self, Thermal},
};
use serde_json::Value;
use std::{
    io::{self, BufRead, BufReader, IsTerminal, Read, Write},
    process::{Command, Stdio},
    sync::mpsc,
    time::{Duration, Instant},
};

pub enum Output {
    Live,
    Buffered,
    Code,
}
pub fn generate(body: &Value, output: Output) -> Result<String, String> {
    let buffer = !matches!(output, Output::Live);
    let mode = settings::load()?;
    let initial = (mode != Thermal::Off).then(settings::temperature).flatten();
    let mut temp = settings::check(mode, initial)?;
    let mut child = Command::new("curl")
        .args([
            "-q",
            "--noproxy",
            "*",
            "-sSN",
            "--connect-timeout",
            "2",
            "--max-time",
            if body["options"]["num_predict"].as_u64().unwrap_or(0) > 512 {
                "420"
            } else {
                "120"
            },
            "--max-filesize",
            "1048576",
            "-H",
            "Content-Type: application/json",
            "--data-binary",
            "@-",
            if body["messages"].is_array() {
                "http://127.0.0.1:11434/api/chat"
            } else {
                "http://127.0.0.1:11434/api/generate"
            },
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let source = child.stdout.take().unwrap();
    let (tx, rx) = mpsc::sync_channel(8);
    std::thread::spawn(move || {
        for line in BufReader::new(source.take(1048576)).lines() {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    let tty = io::stderr().is_terminal();
    let started = Instant::now();
    if tty {
        eprintln!(
            "{} · CPU threads {} · Review commands before running.",
            clean(body["model"].as_str().unwrap_or("")),
            body["options"]["num_thread"]
        );
    } else {
        eprintln!("Untrusted model output. Review commands before running them.");
    }
    let result = (|| -> Result<String, String> {
        child
            .stdin
            .take()
            .unwrap()
            .write_all(body.to_string().as_bytes())
            .map_err(|e| e.to_string())?;
        let mut answer = String::new();
        let mut last = Instant::now();
        let mut first = None;
        let mut bytes = 0;
        let mut peak = String::new();
        let mut max_reading = initial.unwrap_or(0);
        if initial.is_some() {
            peak = format!(" · peak {temp}")
        }
        if tty {
            eprint!("Loading model… {temp}\r")
        }
        loop {
            if last.elapsed() >= Duration::from_millis(250) {
                if mode != Thermal::Off {
                    let reading = settings::temperature();
                    temp = settings::check(mode, reading)?;
                    if reading.unwrap_or(0) > max_reading {
                        max_reading = reading.unwrap_or(0);
                        peak = format!(" · peak {temp}")
                    }
                }
                last = Instant::now();
            }
            let line = match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(v) => v.map_err(|e| e.to_string())?,
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(_) => return Err("Incomplete Ollama stream".into()),
            };
            if line.trim().is_empty() {
                continue;
            }
            let v: Value = serde_json::from_str(&line).map_err(|_| "Invalid Ollama stream")?;
            if let Some(e) = v["error"].as_str() {
                return Err(clean(e));
            }
            let visible = if body["messages"].is_array() {
                &v["message"]["content"]
            } else {
                &v["response"]
            };
            let part = clean(visible.as_str().unwrap_or(""));
            if first.is_none() && !part.trim().is_empty() {
                first = Some(started.elapsed().as_millis());
            }
            bytes += part.len();
            if tty {
                eprint!("\x1b[K")
            }
            answer.push_str(&part);
            if !buffer && !part.is_empty() {
                let mut out = io::stdout().lock();
                out.write_all(part.as_bytes())
                    .and_then(|_| out.flush())
                    .map_err(|e| e.to_string())?;
            }
            if v["done"] == true {
                if std::env::var("ASK_BENCH").as_deref() == Ok("1") {
                    eprintln!(
                        "ASK_METRIC {}",
                        serde_json::json!({"model":body["model"],"first_ms":first,"tokens":v["eval_count"],"load_ns":v["load_duration"],"reason":v["done_reason"]})
                    );
                }
                if !buffer && !answer.ends_with('\n') {
                    println!()
                }
                if peak.is_empty() && !temp.is_empty() {
                    peak = format!(" · {temp}")
                }
                if let Some(n) = v["eval_count"].as_u64() {
                    eprintln!(
                        "{n}/{} tokens · {:.1}s{peak}",
                        body["options"]["num_predict"],
                        started.elapsed().as_secs_f32()
                    )
                } else {
                    eprintln!("Token count unavailable{peak}")
                }
                if v["done_reason"] == "length" {
                    if matches!(output, Output::Code)
                        && !answer.trim().is_empty()
                        && !answer.contains("<think>")
                        && !answer.contains("</think>")
                    {
                        eprintln!("Incomplete code preview · nothing saved · do not run");
                        let mut err = io::stderr().lock();
                        writeln!(err, "{}", answer.trim_end()).map_err(|e| e.to_string())?;
                        return Err(
                            "Token limit reached. Ask for a smaller version or split the request."
                                .into(),
                        );
                    }
                    return Err("Token limit reached. Answer may be incomplete.".into());
                }
                if answer.trim().is_empty() {
                    return Err("Empty model response".into());
                }
                return Ok(answer);
            }
            if tty {
                eprint!(
                    "\x1b7\x1b[?7l ~{} tokens {temp}\x1b[?7h\x1b8",
                    bytes.div_ceil(4)
                )
            }
        }
    })();
    if result.is_err() {
        let _ = child.kill();
        if tty {
            eprintln!("\x1b[K")
        }
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    let answer = result?;
    if !status.success() {
        return Err(format!("Ollama transfer failed ({status})"));
    }
    Ok(answer)
}
