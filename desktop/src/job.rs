use std::{
    io::{BufReader, Read},
    os::unix::process::CommandExt,
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, SyncSender},
    thread,
};
pub struct Job {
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
    Command::new(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/release/ask"))
}
impl Job {
    pub fn start(cmd: &mut Command) -> std::io::Result<Self> {
        let mut child = cmd
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0)
            .spawn()?;
        let (tx, rx) = mpsc::sync_channel(64);
        pipe(child.stdout.take().unwrap(), tx.clone(), false);
        pipe(child.stderr.take().unwrap(), tx, true);
        Ok(Self {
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
    pub fn status(&self) -> String {
        String::from_utf8_lossy(&self.err)
            .trim()
            .lines()
            .last()
            .unwrap_or_default()
            .to_owned()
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
    fn cancel() {
        let job = Job::start(Command::new("sleep").arg("30")).unwrap();
        let pid = job.child.as_ref().unwrap().id();
        drop(job);
        assert!(!std::path::Path::new(&format!("/proc/{pid}")).exists())
    }
}
