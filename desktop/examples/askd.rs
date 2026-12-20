// Opt-in diagnostic prototype. No clipboard, model or command execution.
use std::{
    env, fs,
    io::{self, Read, Write},
    os::unix::{
        fs::{DirBuilderExt, MetadataExt, PermissionsExt},
        io::AsRawFd,
        net::{UnixListener, UnixStream},
    },
    path::{Path, PathBuf},
    time::Duration,
};
fn private(dir: &Path) -> io::Result<()> {
    let m = fs::symlink_metadata(dir)?;
    if !m.is_dir() || m.uid() != unsafe { libc::geteuid() } || m.mode() & 0o077 != 0 {
        return Err(io::Error::other("unsafe runtime directory"));
    }
    Ok(())
}
fn peer(s: &UnixStream) -> io::Result<()> {
    let mut cred = libc::ucred {
        pid: 0,
        uid: 0,
        gid: 0,
    };
    let mut n = size_of::<libc::ucred>() as libc::socklen_t;
    // Linux fills the supplied ucred for the connected socket.
    let ok = unsafe {
        libc::getsockopt(
            s.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            (&raw mut cred).cast(),
            &mut n,
        )
    };
    if ok != 0 || n as usize != size_of::<libc::ucred>() || cred.uid != unsafe { libc::geteuid() } {
        return Err(io::Error::other("untrusted peer"));
    }
    let t = Some(Duration::from_millis(300));
    s.set_read_timeout(t)?;
    s.set_write_timeout(t)
}
fn handle(mut stream: UnixStream) -> io::Result<()> {
    peer(&stream)?;
    let mut buf = [0; 16];
    let n = (&mut stream).take(16).read(&mut buf)?;
    if n == 0 {
        return Ok(());
    }
    let mut request = buf[..n].to_vec();
    if !request.ends_with(b"\n") && n < 16 {
        use std::io::BufRead;
        io::BufReader::new((&mut stream).take((16 - n) as u64)).read_until(b'\n', &mut request)?;
    }
    let result = match request.as_slice() {
        b"v1 ping\n" => "pong".to_string(),
        b"v1 ram\n" => fs::read_to_string("/proc/meminfo")?
            .lines()
            .find(|s| s.starts_with("MemAvailable:"))
            .ok_or_else(|| io::Error::other("no RAM reading"))?
            .to_owned(),
        _ => "invalid request".into(),
    };
    writeln!(stream, "{result}")
}
struct Cleanup(PathBuf);
impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
fn main() -> io::Result<()> {
    let base = PathBuf::from(
        env::var_os("XDG_RUNTIME_DIR")
            .ok_or_else(|| io::Error::other("missing XDG_RUNTIME_DIR"))?,
    );
    if !base.is_absolute() {
        return Err(io::Error::other("relative runtime path"));
    }
    private(&base)?;
    let dir = base.join("ask-preview");
    let path = dir.join("ask.sock");
    let arg = env::args().nth(1).unwrap_or_default();
    match arg.as_str() {
        "serve" => {
            if let Err(e) = fs::DirBuilder::new().mode(0o700).create(&dir)
                && e.kind() != io::ErrorKind::AlreadyExists
            {
                return Err(e);
            }
            private(&dir)?;
            let listener = UnixListener::bind(&path)?;
            let _cleanup = Cleanup(path.clone());
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
            // Exit after one minute without a client.
            listener.set_nonblocking(true)?;
            let mut fd = libc::pollfd {
                fd: listener.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            };
            loop {
                // One valid listener descriptor, borrowed for the duration of poll.
                match unsafe { libc::poll(&mut fd, 1, 60000) } {
                    0 => break,
                    -1 => return Err(io::Error::last_os_error()),
                    _ => {
                        let (s, _) = listener.accept()?;
                        let _ = handle(s);
                    }
                }
            }
            Ok(())
        }
        "ping" | "ram" => {
            private(&dir)?;
            let mut s = UnixStream::connect(path)?;
            peer(&s)?;
            writeln!(s, "v1 {arg}")?;
            let mut response = String::new();
            s.take(128).read_to_string(&mut response)?;
            if !response.ends_with('\n') {
                return Err(io::Error::other("incomplete response"));
            }
            print!("{response}");
            Ok(())
        }
        _ => Err(io::Error::other("use serve, ping or ram")),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn protocol() {
        for (msg, expected) in [
            ("v1 ping\n", "pong"),
            ("v1 ram\n", "MemAvailable:"),
            ("v1 exec\n", "invalid"),
            ("1234567890123456", "invalid"),
        ] {
            let (mut a, b) = UnixStream::pair().unwrap();
            a.write_all(msg.as_bytes()).unwrap();
            handle(b).unwrap();
            let mut r = String::new();
            a.read_to_string(&mut r).unwrap();
            assert!(r.starts_with(expected))
        }
    }
    #[test]
    fn stalled() {
        let (_a, b) = UnixStream::pair().unwrap();
        assert!(handle(b).is_err())
    }
    #[test]
    fn disconnected() {
        let (mut a, b) = UnixStream::pair().unwrap();
        a.write_all(b"v1 ping\n").unwrap();
        drop(a);
        assert!(handle(b).is_err())
    }
}
