#[cfg(not(target_os = "linux"))]
compile_error!("viewer.rs supports Linux only");

use std::fs::{self, File, OpenOptions};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;

const TRUSTED_BIN_DIR: &str = "/usr/bin";
const PROC_STDIN_PATH: &str = "/proc/self/fd/0";

use libc::{O_CLOEXEC, O_NOFOLLOW, O_NONBLOCK};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FileKind {
    Pdf,
    Txt,
    Md,
}

impl FileKind {
    fn from_path(path: &Path) -> Result<Self, String> {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .ok_or_else(|| "unsupported or missing file extension".to_string())?;
        if ext.eq_ignore_ascii_case("pdf") {
            Ok(Self::Pdf)
        } else if ext.eq_ignore_ascii_case("txt") {
            Ok(Self::Txt)
        } else if ext.eq_ignore_ascii_case("md") {
            Ok(Self::Md)
        } else {
            Err("only PDF, TXT, and MD files are supported".into())
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Pdf => "PDF",
            Self::Txt => "TXT",
            Self::Md => "MD",
        }
    }

    fn viewers(self) -> &'static [&'static str] {
        match self {
            Self::Pdf => &[
                "/usr/bin/evince",
                "/usr/bin/okular",
                "/usr/bin/zathura",
                "/usr/bin/atril",
                "/usr/bin/xpdf",
            ],
            Self::Txt | Self::Md => &[
                "/usr/bin/gnome-text-editor",
                "/usr/bin/gedit",
                "/usr/bin/kate",
                "/usr/bin/mousepad",
                "/usr/bin/kwrite",
                "/usr/bin/featherpad",
                "/usr/bin/zenity",
            ],
        }
    }
}

pub struct Viewer {
    file: File,
    orig_path: PathBuf,
    canon_path: PathBuf,
    kind: FileKind,
    dev: u64,
    ino: u64,
    changed: (i64, i64),
    viewer: Option<&'static str>,
}

impl Viewer {
    pub fn new(path: &std::path::Path) -> Result<Self, String> {
        let orig_path = normalize_input_path(path)?;
        let kind = FileKind::from_path(&orig_path)?;
        let (file, dev, ino) = open_regular_nofollow(&orig_path)?;
        let canon_path =
            fs::canonicalize(&orig_path).map_err(|e| format!("cannot canonicalize target: {e}"))?;
        if FileKind::from_path(&canon_path)? != kind {
            return Err("canonical target extension mismatch".into());
        }
        let cmeta = fs::symlink_metadata(&canon_path)
            .map_err(|e| format!("cannot stat canonical target: {e}"))?;
        if cmeta.file_type().is_symlink() || !cmeta.file_type().is_file() {
            return Err("canonical target must be a non-symlink regular file".into());
        }
        if cmeta.dev() != dev || cmeta.ino() != ino {
            return Err("canonical target identity mismatch".into());
        }
        let viewer = select_trusted_viewer(kind);
        let m = file.metadata().map_err(|e| e.to_string())?;
        if m.mode() & 0o111 != 0 {
            return Err("Executable documents are refused.".into());
        }
        Ok(Self {
            changed: (m.ctime(), m.ctime_nsec()),
            file,
            orig_path,
            canon_path,
            kind,
            dev,
            ino,
            viewer,
        })
    }

    pub fn available(&self) -> bool {
        self.viewer.is_some()
    }
    pub fn label(&self) -> String {
        match self.viewer {
            Some(path) => {
                let name = Path::new(path)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(path);
                format!("{} via {name}", self.kind.as_str())
            }
            None => format!("{} (no trusted viewer available)", self.kind.as_str()),
        }
    }

    pub fn send(self) -> Result<String, String> {
        self.validate_at_send()?;
        let viewer = self
            .viewer
            .ok_or("No supported trusted viewer is installed.")?;
        validate_trusted_viewer(viewer)?;
        let mut child = build_command(viewer, self.file)
            .spawn()
            .map_err(|e| format!("failed to launch {viewer}: {e}"))?;
        let pid = child.id();
        std::thread::sleep(std::time::Duration::from_millis(100));
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())?
            && !status.success()
        {
            return Err(format!("Viewer exited with {status}"));
        }
        let _ = thread::Builder::new()
            .name("viewer-reap".into())
            .spawn(move || {
                let _ = child.wait();
            });
        Ok(format_submitted(self.kind, viewer, pid))
    }

    fn validate_at_send(&self) -> Result<(), String> {
        let fmeta = self
            .file
            .metadata()
            .map_err(|e| format!("cannot fstat pinned target: {e}"))?;
        if (fmeta.ctime(), fmeta.ctime_nsec()) != self.changed
            || !fmeta.file_type().is_file()
            || fmeta.dev() != self.dev
            || fmeta.ino() != self.ino
        {
            return Err("pinned descriptor identity mismatch".into());
        }
        if FileKind::from_path(&self.orig_path)? != self.kind
            || FileKind::from_path(&self.canon_path)? != self.kind
        {
            return Err("target extension mismatch".into());
        }
        let current_canon = fs::canonicalize(&self.orig_path)
            .map_err(|e| format!("cannot canonicalize target at send: {e}"))?;
        if current_canon != self.canon_path {
            return Err("target path changed since pinning".into());
        }
        let (_, odev, oino) = open_regular_nofollow(&self.orig_path)?;
        if odev != self.dev || oino != self.ino {
            return Err("target identity changed at original path".into());
        }
        let (_, cdev, cino) = open_regular_nofollow(&self.canon_path)?;
        if cdev != self.dev || cino != self.ino {
            return Err("target identity changed at canonical path".into());
        }
        Ok(())
    }
}

fn normalize_input_path(path: &Path) -> Result<PathBuf, String> {
    let bytes = path.as_os_str().as_bytes();
    if bytes.is_empty() {
        return Err("empty path".into());
    }
    if bytes.contains(&0) {
        return Err("path contains NUL byte".into());
    }
    if bytes.ends_with(b"/") {
        return Err("path must name a regular file".into());
    }
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("parent traversal '..' is not allowed".into());
    }
    if path.is_absolute() {
        Ok(path.to_path_buf())
    } else {
        let cwd = std::env::current_dir()
            .map_err(|e| format!("cannot resolve working directory: {e}"))?;
        Ok(cwd.join(path))
    }
}

fn open_regular_nofollow(path: &Path) -> Result<(File, u64, u64), String> {
    let lmeta = fs::symlink_metadata(path).map_err(|e| format!("cannot stat target: {e}"))?;
    if lmeta.file_type().is_symlink() {
        return Err("refusing symlink target".into());
    }
    if !lmeta.file_type().is_file() {
        return Err("target must be a regular file".into());
    }
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(O_NOFOLLOW | O_NONBLOCK | O_CLOEXEC)
        .open(path)
        .map_err(|e| format!("cannot pin target: {e}"))?;
    let fmeta = file
        .metadata()
        .map_err(|e| format!("cannot fstat target: {e}"))?;
    if !fmeta.file_type().is_file() {
        return Err("pinned descriptor is not a regular file".into());
    }
    if fmeta.dev() != lmeta.dev() || fmeta.ino() != lmeta.ino() {
        return Err("target identity changed while pinning".into());
    }
    Ok((file, fmeta.dev(), fmeta.ino()))
}

fn select_trusted_viewer(kind: FileKind) -> Option<&'static str> {
    kind.viewers()
        .iter()
        .copied()
        .find(|candidate| validate_trusted_viewer(candidate).is_ok())
}

fn validate_trusted_viewer(candidate: &str) -> Result<(), String> {
    validate_root_owned_exec(Path::new(candidate), Path::new(TRUSTED_BIN_DIR), 0)
}

fn validate_root_owned_exec(
    bin: &Path,
    expected_dir: &Path,
    expected_uid: u32,
) -> Result<(), String> {
    if bin.parent() != Some(expected_dir) {
        return Err("viewer must reside directly in trusted /usr/bin".into());
    }
    let dir_meta = fs::symlink_metadata(expected_dir)
        .map_err(|e| format!("cannot stat viewer directory: {e}"))?;
    if dir_meta.file_type().is_symlink() || !dir_meta.file_type().is_dir() {
        return Err("viewer directory must be a real directory".into());
    }
    if dir_meta.uid() != expected_uid || (dir_meta.mode() & 0o022) != 0 {
        return Err("viewer directory is not safely owned".into());
    }
    let bin_meta =
        fs::symlink_metadata(bin).map_err(|e| format!("cannot stat viewer binary: {e}"))?;
    if bin_meta.file_type().is_symlink() || !bin_meta.file_type().is_file() {
        return Err("viewer binary must be a non-symlink regular file".into());
    }
    if bin_meta.uid() != expected_uid {
        return Err("viewer binary has untrusted owner".into());
    }
    let mode = bin_meta.mode();
    if (mode & 0o022) != 0 {
        return Err("viewer binary must not be group- or world-writable".into());
    }
    if (mode & 0o6000) != 0 {
        return Err("viewer binary must not be setuid or setgid".into());
    }
    if (mode & 0o111) == 0 {
        return Err("viewer binary is not executable".into());
    }
    Ok(())
}

fn build_command(viewer: &str, file: File) -> Command {
    let mut cmd = Command::new(viewer);
    if viewer == "/usr/bin/zenity" {
        cmd.args([
            "--text-info",
            "--title=ASK document viewer",
            "--width=620",
            "--height=420",
        ]);
    } else {
        cmd.arg(PROC_STDIN_PATH);
    }
    cmd.stdin(Stdio::from(file))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .current_dir("/");
    for var in [
        "LD_PRELOAD",
        "LD_LIBRARY_PATH",
        "LD_AUDIT",
        "GCONV_PATH",
        "GTK_MODULES",
    ] {
        cmd.env_remove(var);
    }
    cmd
}

fn format_submitted(kind: FileKind, viewer: &str, pid: u32) -> String {
    format!(
        "Sent to viewer · {} · {viewer} (pid {pid}) · display not confirmed",
        kind.as_str()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let id = COUNTER.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "ask_viewer_test_{}_{}_{}",
                std::process::id(),
                nanos,
                id
            ));
            fs::create_dir(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn rejects_unsupported_and_invalid_paths() {
        let tmp = TempDir::new();
        for name in ["a.sh", "a.html", "a.markdown", "noext"] {
            let p = tmp.0.join(name);
            fs::write(&p, b"data").unwrap();
            assert!(Viewer::new(&p).is_err(), "{name} should be rejected");
        }
        let dir_pdf = tmp.0.join("dir.pdf");
        fs::create_dir(&dir_pdf).unwrap();
        assert!(Viewer::new(&dir_pdf).is_err());

        let target = tmp.0.join("real.txt");
        fs::write(&target, b"ok").unwrap();
        let link = tmp.0.join("link.txt");
        symlink(&target, &link).unwrap();
        assert!(Viewer::new(&link).is_err());

        assert!(Viewer::new(Path::new("")).is_err());
        assert!(Viewer::new(&tmp.0.join("..").join("real.txt")).is_err());
        assert!(Viewer::new(&tmp.0.join("missing.txt")).is_err());
    }

    #[test]
    fn accepts_pdf_txt_md_case_insensitively_and_formats_label() {
        let tmp = TempDir::new();
        for (name, tag) in [("doc.PDF", "PDF"), ("note.Txt", "TXT"), ("read.md", "MD")] {
            let p = tmp.0.join(name);
            fs::write(&p, b"sample").unwrap();
            let v = Viewer::new(&p).unwrap();
            assert!(v.label().starts_with(tag));
        }
    }

    #[test]
    fn send_rejects_deleted_replaced_symlinked_and_retargeted_files() {
        let tmp = TempDir::new();

        // Deleted before send.
        let p_del = tmp.0.join("del.txt");
        fs::write(&p_del, b"1").unwrap();
        let v_del = Viewer::new(&p_del).unwrap();
        fs::remove_file(&p_del).unwrap();
        assert!(v_del.send().is_err());

        // Replaced with a different inode before send.
        let p_rep = tmp.0.join("rep.md");
        let p_new = tmp.0.join("new.md");
        fs::write(&p_rep, b"orig").unwrap();
        let v_rep = Viewer::new(&p_rep).unwrap();
        fs::write(&p_new, b"swap").unwrap();
        fs::rename(&p_new, &p_rep).unwrap();
        assert!(v_rep.send().is_err());

        // Replaced with a symlink before send.
        let p_sym = tmp.0.join("sym.pdf");
        let p_other = tmp.0.join("other.pdf");
        fs::write(&p_sym, b"%PDF").unwrap();
        fs::write(&p_other, b"%PDF").unwrap();
        let v_sym = Viewer::new(&p_sym).unwrap();
        fs::remove_file(&p_sym).unwrap();
        symlink(&p_other, &p_sym).unwrap();
        assert!(v_sym.send().is_err());

        // Ancestor symlink retargeted (even with hardlink sharing same inode).
        let dir_a = tmp.0.join("dir_a");
        let dir_b = tmp.0.join("dir_b");
        fs::create_dir(&dir_a).unwrap();
        fs::create_dir(&dir_b).unwrap();
        let file_a = dir_a.join("same.txt");
        let file_b = dir_b.join("same.txt");
        fs::write(&file_a, b"same").unwrap();
        fs::hard_link(&file_a, &file_b).unwrap();
        let parent_link = tmp.0.join("parent_link");
        symlink(&dir_a, &parent_link).unwrap();
        let v_parent = Viewer::new(&parent_link.join("same.txt")).unwrap();
        fs::remove_file(&parent_link).unwrap();
        symlink(&dir_b, &parent_link).unwrap();
        assert!(v_parent.send().is_err());
    }

    #[test]
    fn validates_trusted_viewer_binary_properties() {
        let tmp = TempDir::new();
        let uid = fs::metadata("/proc/self").unwrap().uid();
        let bin_dir = tmp.0.join("bin");
        fs::create_dir(&bin_dir).unwrap();
        fs::set_permissions(&bin_dir, fs::Permissions::from_mode(0o755)).unwrap();

        let bin = bin_dir.join("viewer");
        fs::write(&bin, b"stub").unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(validate_root_owned_exec(&bin, &bin_dir, uid).is_ok());

        for bad_mode in [0o775, 0o757, 0o644, 0o4755] {
            fs::set_permissions(&bin, fs::Permissions::from_mode(bad_mode)).unwrap();
            assert!(
                validate_root_owned_exec(&bin, &bin_dir, uid).is_err(),
                "mode {bad_mode:o} should fail"
            );
        }
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();

        let bin_link = bin_dir.join("viewer_link");
        symlink(&bin, &bin_link).unwrap();
        assert!(validate_root_owned_exec(&bin_link, &bin_dir, uid).is_err());

        assert!(validate_root_owned_exec(&bin, Path::new("/usr/bin"), uid).is_err());
        if uid != 0 {
            assert!(validate_root_owned_exec(&bin, &bin_dir, 0).is_err());
        }
    }

    #[test]
    fn command_spawns_via_proc_fd_zero_without_shell_and_never_claims_opened() {
        let tmp = TempDir::new();
        let p = tmp.0.join("note.txt");
        fs::write(&p, b"hello").unwrap();
        let (file, _, _) = open_regular_nofollow(&p).unwrap();
        let cmd = build_command("/usr/bin/evince", file);
        assert_eq!(cmd.get_program(), OsStr::new("/usr/bin/evince"));
        let args: Vec<&OsStr> = cmd.get_args().collect();
        assert_eq!(args, vec![OsStr::new("/proc/self/fd/0")]);
        assert_eq!(cmd.get_current_dir(), Some(Path::new("/")));
        assert!(
            cmd.get_envs()
                .any(|(k, v)| k == OsStr::new("LD_PRELOAD") && v.is_none())
        );
        let msg = format_submitted(FileKind::Pdf, "/usr/bin/evince", 42);
        assert!(!msg.to_ascii_lowercase().contains("opened"));
        assert!(msg.contains("not confirmed"));
    }
}
