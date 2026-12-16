use std::{
    process::{Command, Stdio},
    thread,
    time::Duration,
};
pub fn ensure() -> Result<(), String> {
    if std::env::var("ASK_AUTOSTART").as_deref() == Ok("0") {
        return Err(
            "Ollama is offline. Start it with OLLAMA_NO_CLOUD=1 ollama serve (ASK_AUTOSTART=0)."
                .into(),
        );
    }
    eprintln!("Starting local Ollama…");
    let hint =
        "Could not start local Ollama. Run OLLAMA_NO_CLOUD=1 ollama serve in another terminal.";
    if !std::path::Path::new("/usr/bin/ollama").is_file() {
        return Err(hint.into());
    }
    // A fixed transient unit serializes concurrent launches. Never stop an existing service.
    let status = Command::new("/usr/bin/systemd-run")
        .args([
            "--user",
            "--quiet",
            "--collect",
            "--unit=ask-ollama",
            "--setenv=OLLAMA_NO_CLOUD=1",
            "--setenv=OLLAMA_HOST=127.0.0.1:11434",
            "/usr/bin/ollama",
            "serve",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|_| hint)?;
    for _ in 0..if status.success() { 60 } else { 15 } {
        thread::sleep(Duration::from_millis(100));
        if std::net::TcpStream::connect_timeout(
            &std::net::SocketAddr::from(([127, 0, 0, 1], 11434)),
            Duration::from_millis(100),
        )
        .is_ok()
        {
            return Ok(());
        }
    }
    Err(hint.into())
}
