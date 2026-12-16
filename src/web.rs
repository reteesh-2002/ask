use std::io::{BufRead, IsTerminal, Write};
use std::process::{Command, Stdio};
pub fn research(text: &str, input: &mut (impl BufRead + IsTerminal)) -> Result<String, String> {
    if std::env::var("ASK_WEB").as_deref() != Ok("1") {
        return Err("Web disabled. Start chat with ASK_WEB=1 to opt in.".into());
    }
    let (url, question) = text
        .split_once(' ')
        .ok_or("Use /web https://example.org QUESTION")?;
    if !url.starts_with("https://")
        || !url.is_ascii()
        || url.contains(char::is_control)
        || question.trim().is_empty()
    {
        return Err("Provide an HTTPS URL and a question".into());
    }
    if !input.is_terminal() || !std::io::stderr().is_terminal() {
        return Err("Web requires interactive consent.".into());
    }
    eprint!("Fetch {url} directly? The URL goes to the host. Your question stays local. [y/N] ");
    let mut reply = String::new();
    input.read_line(&mut reply).map_err(|e| e.to_string())?;
    if reply.trim() != "y" {
        return Ok("Cancelled.".into());
    }
    let program = concat!(
        include_str!("../web/extract.py"),
        "\n",
        include_str!("../web/fetch.py")
    );
    let mut child = Command::new("/usr/bin/python3")
        .args(["-I", "-B", "-c", program])
        .env_clear()
        .env("ASK_WEB", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let data = serde_json::json!([url, question]).to_string();
    let sent = child.stdin.take().unwrap().write_all(data.as_bytes());
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    sent.map_err(|e| e.to_string())?;
    if !out.status.success() {
        let msg = String::from_utf8_lossy(&out.stderr);
        return Err(if msg.is_empty() {
            "Web lookup timed out or stopped.".into()
        } else {
            msg.trim().into()
        });
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().into())
}
