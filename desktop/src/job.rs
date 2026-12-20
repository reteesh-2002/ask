use std::{
    io::{BufReader, Read},
    os::unix::process::CommandExt,
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, SyncSender},
    thread,
};
pub struct Job {
    pub succeeded: bool,
    child: Option<Child>,
    rx: Receiver<(bool, Vec<u8>)>,
    out: Vec<u8>,
    err: Vec<u8>,
}
fn pipe(stream: impl Read + Send + 'static, tx: SyncSender<(bool, Vec<u8>)>, err: bool) {
    thread::spawn(move || {
        let mut input = BufReader::new(stream);
        let mut buf = [0; 4096];
        while let Ok(n) = input.read(&mut buf) {
            if n == 0 || tx.send((err, buf[..n].to_vec())).is_err() {
                break;
            }
        }
    });
}
pub fn cli() -> Command {
    // Installed companions live together. Only the development binary uses the checkout.
    let dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(std::path::Path::to_owned));
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    match dir {
        Some(p) if !p.starts_with(root.join("target")) => Command::new(p.join("ask")),
        _ => Command::new(root.join("../target/release/ask")),
    }
}
impl Job {
    pub fn start(cmd: &mut Command) -> std::io::Result<Self> {
        Self::with_input(cmd, None)
    }
    pub fn with_input(cmd: &mut Command, input: Option<&str>) -> std::io::Result<Self> {
        use std::io::Write;
        let mut child = cmd
            .stdin(if input.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0)
            .spawn()?;
        let (tx, rx) = mpsc::sync_channel(64);
        if let Some(data) = input {
            let mut stdin = child.stdin.take().unwrap();
            let bytes = data.as_bytes().to_vec();
            let errors = tx.clone();
            thread::spawn(move || {
                if stdin.write_all(&bytes).is_err() {
                    let _ = errors.send((true, b"Selection delivery failed.\n".to_vec()));
                }
            });
        }
        pipe(child.stdout.take().unwrap(), tx.clone(), false);
        pipe(child.stderr.take().unwrap(), tx, true);
        Ok(Self {
            succeeded: false,
            child: Some(child),
            rx,
            out: vec![],
            err: vec![],
        })
    }
    pub fn poll(&mut self) -> bool {
        loop {
            match self.rx.try_recv() {
                Ok((err, data)) => {
                    if err {
                        self.err.extend(data)
                    } else {
                        self.out.extend(data)
                    }
                }
                Err(mpsc::TryRecvError::Empty) => return false,
                Err(mpsc::TryRecvError::Disconnected) => break,
            }
        }
        let child = self.child.as_mut().unwrap();
        match child.try_wait() {
            Ok(None) => false,
            Ok(Some(status)) => {
                self.succeeded = status.success();
                self.child = None;
                if !status.success() && self.err.is_empty() {
                    self.err.extend(status.to_string().bytes());
                }
                true
            }
            Err(e) => {
                self.err.extend(e.to_string().bytes());
                true
            }
        }
    }
    pub fn output(&self) -> String {
        String::from_utf8_lossy(&self.out).trim().to_owned()
    }
    pub fn progress(&self) -> f32 {
        let log = String::from_utf8_lossy(&self.err);
        log.lines()
            .rev()
            .find_map(|line| {
                let (done, total) = line.strip_prefix("Selection progress ")?.split_once('/')?;
                let total = total.parse::<usize>().ok()?;
                Some(done.parse::<usize>().ok()? as f32 / total.max(1) as f32)
            })
            .unwrap_or(0.)
            .clamp(0., 1.)
    }
    pub fn status(&self) -> String {
        let log = String::from_utf8_lossy(&self.err);
        log.trim().lines().last().unwrap_or_default().to_owned()
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        if let Some(child) = self.child.as_mut() {
            // Only this owner reaps the child, so the group ID is still reserved.
            unsafe {
                libc::killpg(child.id() as i32, libc::SIGKILL);
            }
            let _ = child.wait();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn streams() {
        let mut job =
            Job::start(Command::new("sh").args(["-c", "printf 'Hello 🌍'; printf 'stats' >&2"]))
                .unwrap();
        for _ in 0..200 {
            if job.poll() {
                assert_eq!(job.output(), "Hello 🌍");
                assert_eq!(job.status(), "stats");
                assert!(job.child.is_none());
                return;
            }
            thread::sleep(std::time::Duration::from_millis(5))
        }
        panic!("timeout")
    }
    #[test]
    fn progress_uses_latest_completed_fraction() {
        let mut job = Job::start(Command::new("sleep").arg("20")).unwrap();
        job.err = b"Selection progress 0/4\nloading\nSelection progress 3/4\nother log\n".to_vec();
        assert_eq!(job.progress(), 0.75);
    }
    #[test]
    fn cancel() {
        let job = Job::start(Command::new("sleep").arg("30")).unwrap();
        let pid = job.child.as_ref().unwrap().id();
        drop(job);
        assert!(!std::path::Path::new(&format!("/proc/{pid}")).exists())
    }
}
