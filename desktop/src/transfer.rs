#[cfg(not(target_os = "linux"))]
compile_error!("transfer.rs requires Linux");

use std::ffi::{CStr, CString, c_int};
use std::fs::{File, Metadata};
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::os::unix::io::{AsRawFd, FromRawFd};
use std::path::{Path, PathBuf};

use libc::{
    AT_FDCWD, EEXIST, ENOENT, EXDEV, O_CLOEXEC, O_DIRECTORY, O_NOFOLLOW, O_PATH, RENAME_NOREPLACE,
    openat, renameat2,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DirIdentity {
    dev: u64,
    ino: u64,
}

impl DirIdentity {
    fn from_meta(meta: &Metadata) -> Self {
        Self {
            dev: meta.dev(),
            ino: meta.ino(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Identity {
    dev: u64,
    ino: u64,
    mode: u32,
    size: u64,
    nlink: u64,
    ctime: i64,
    ctime_nsec: i64,
}

impl Identity {
    fn from_meta(meta: &Metadata) -> Self {
        Self {
            dev: meta.dev(),
            ino: meta.ino(),
            mode: meta.mode(),
            size: meta.size(),
            nlink: meta.nlink(),
            ctime: meta.ctime(),
            ctime_nsec: meta.ctime_nsec(),
        }
    }

    fn same_file_shape(&self, other: &Self) -> bool {
        self.dev == other.dev
            && self.ino == other.ino
            && self.mode == other.mode
            && self.size == other.size
            && self.nlink == other.nlink
    }
}

pub struct Transfer {
    src: PathBuf,
    dst: PathBuf,
    src_dir: File,
    dst_dir: File,
    src_name: CString,
    dst_name: CString,
    src_file: File,
    src_id: Identity,
    src_dir_id: DirIdentity,
    dst_dir_id: DirIdentity,
}

impl Transfer {
    /// Prepares a verified single-file move. Caller validates scopes and expiry.
    pub fn new(src: &Path, dst: &Path) -> Result<Self, String> {
        let (src_parents, src_name) = split_path(src)?;
        let (dst_parents, dst_name) = split_path(dst)?;

        let (src_dir, src_dir_id) = pin_dir(&src_parents)?;
        let (dst_dir, dst_dir_id) = pin_dir(&dst_parents)?;

        if src_dir_id == dst_dir_id && src_name == dst_name {
            return Err("source and destination are identical".into());
        }
        if src_dir_id.dev != dst_dir_id.dev {
            return Err("cross-device transfer rejected".into());
        }

        let src_file = open_at(Some(&src_dir), &src_name, O_PATH | O_NOFOLLOW | O_CLOEXEC)
            .map_err(|e| format!("cannot open source: {e}"))?;
        let src_meta = src_file
            .metadata()
            .map_err(|e| format!("cannot stat source: {e}"))?;
        let src_id = validate_file_meta(&src_meta)?;
        if src_id.dev != src_dir_id.dev {
            return Err("source device does not match parent directory".into());
        }

        ensure_absent(&dst_dir, &dst_name)?;

        Ok(Self {
            src: src.to_path_buf(),
            dst: dst.to_path_buf(),
            src_dir,
            dst_dir,
            src_name,
            dst_name,
            src_file,
            src_id,
            src_dir_id,
            dst_dir_id,
        })
    }

    /// Atomically moves the pinned file with `renameat2(RENAME_NOREPLACE)`,
    /// verifies postconditions, and returns the verified reverse transfer for undo.
    pub fn apply(self) -> Result<Self, String> {
        verify_pinned_dir(&self.src_dir, self.src_dir_id, "source")?;
        verify_pinned_dir(&self.dst_dir, self.dst_dir_id, "destination")?;
        if self.src_dir_id.dev != self.dst_dir_id.dev {
            return Err("cross-device transfer rejected".into());
        }

        let (src_parents, _) = split_path(&self.src)?;
        let (dst_parents, _) = split_path(&self.dst)?;
        verify_dir_path(&src_parents, self.src_dir_id, "source")?;
        verify_dir_path(&dst_parents, self.dst_dir_id, "destination")?;

        let pinned_meta = self
            .src_file
            .metadata()
            .map_err(|e| format!("cannot stat pinned source: {e}"))?;
        if validate_file_meta(&pinned_meta)? != self.src_id {
            return Err("source identity changed before apply".into());
        }

        let current_src = open_at(
            Some(&self.src_dir),
            &self.src_name,
            O_PATH | O_NOFOLLOW | O_CLOEXEC,
        )
        .map_err(|e| format!("cannot reopen source: {e}"))?;
        let current_meta = current_src
            .metadata()
            .map_err(|e| format!("cannot stat current source: {e}"))?;
        if validate_file_meta(&current_meta)? != self.src_id {
            return Err("source identity changed before apply".into());
        }

        ensure_absent(&self.dst_dir, &self.dst_name)?;

        let rc = unsafe {
            renameat2(
                self.src_dir.as_raw_fd(),
                self.src_name.as_ptr(),
                self.dst_dir.as_raw_fd(),
                self.dst_name.as_ptr(),
                RENAME_NOREPLACE,
            )
        };
        if rc != 0 {
            let err = io::Error::last_os_error();
            return Err(match err.raw_os_error() {
                Some(EEXIST) => "destination already exists (RENAME_NOREPLACE)".into(),
                Some(EXDEV) => "cross-device transfer rejected".into(),
                _ => format!("renameat2 failed: {err}"),
            });
        }

        let dst_file = open_at(
            Some(&self.dst_dir),
            &self.dst_name,
            O_PATH | O_NOFOLLOW | O_CLOEXEC,
        )
        .map_err(|e| format!("postcondition failed: cannot open destination: {e}"))?;
        let dst_meta = dst_file
            .metadata()
            .map_err(|e| format!("postcondition failed: cannot stat destination: {e}"))?;
        let post_dst_id =
            validate_file_meta(&dst_meta).map_err(|e| format!("postcondition failed: {e}"))?;
        let post_pinned_meta = self
            .src_file
            .metadata()
            .map_err(|e| format!("postcondition failed: cannot stat pinned file: {e}"))?;
        let post_pinned_id = Identity::from_meta(&post_pinned_meta);

        if post_dst_id != post_pinned_id || !post_dst_id.same_file_shape(&self.src_id) {
            return Err("postcondition failed: moved file identity mismatch".into());
        }
        if (post_dst_id.ctime, post_dst_id.ctime_nsec) < (self.src_id.ctime, self.src_id.ctime_nsec)
        {
            return Err("postcondition failed: moved file ctime moved backwards".into());
        }

        match open_at(
            Some(&self.src_dir),
            &self.src_name,
            O_PATH | O_NOFOLLOW | O_CLOEXEC,
        ) {
            Ok(_) => return Err("postcondition failed: source still exists".into()),
            Err(e) if e.raw_os_error() == Some(ENOENT) => {}
            Err(e) => return Err(format!("postcondition failed: source check: {e}")),
        }

        verify_dir_path(&src_parents, self.src_dir_id, "source")?;
        verify_dir_path(&dst_parents, self.dst_dir_id, "destination")?;

        Ok(Self {
            src: self.dst,
            dst: self.src,
            src_dir: self.dst_dir,
            dst_dir: self.src_dir,
            src_name: self.dst_name,
            dst_name: self.src_name,
            src_file: dst_file,
            src_id: post_dst_id,
            src_dir_id: self.dst_dir_id,
            dst_dir_id: self.src_dir_id,
        })
    }
}

fn split_path(path: &Path) -> Result<(Vec<CString>, CString), String> {
    let bytes = path.as_os_str().as_bytes();
    if bytes.len() < 2 || bytes[0] != b'/' || bytes.ends_with(b"/") {
        return Err("path must be an absolute file path without a trailing slash".into());
    }
    let mut segs = Vec::new();
    for seg in bytes[1..].split(|&b| b == b'/') {
        if seg.is_empty() || seg == b"." || seg == b".." {
            return Err("path must not contain empty, '.' or '..' segments".into());
        }
        let c = CString::new(seg).map_err(|_| "path contains NUL byte".to_string())?;
        segs.push(c);
    }
    let name = segs
        .pop()
        .ok_or_else(|| "path must name a file".to_string())?;
    if name.as_bytes().starts_with(b".") {
        return Err("hidden files are rejected".into());
    }
    Ok((segs, name))
}

fn open_at(dir: Option<&File>, name: &CStr, flags: c_int) -> io::Result<File> {
    let dirfd = dir.map_or(AT_FDCWD, File::as_raw_fd);
    let fd = unsafe { openat(dirfd, name.as_ptr(), flags) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(unsafe { File::from_raw_fd(fd) })
}

fn pin_dir(components: &[CString]) -> Result<(File, DirIdentity), String> {
    let mut dir = open_at(None, c"/", O_PATH | O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC)
        .map_err(|e| format!("cannot open root directory: {e}"))?;
    for seg in components {
        dir = open_at(
            Some(&dir),
            seg,
            O_PATH | O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC,
        )
        .map_err(|e| format!("cannot pin directory component {seg:?}: {e}"))?;
    }
    let meta = dir
        .metadata()
        .map_err(|e| format!("cannot stat pinned directory: {e}"))?;
    if !meta.file_type().is_dir() {
        return Err("pinned path component is not a directory".into());
    }
    Ok((dir, DirIdentity::from_meta(&meta)))
}

fn verify_pinned_dir(dir: &File, expected: DirIdentity, label: &str) -> Result<(), String> {
    let meta = dir
        .metadata()
        .map_err(|e| format!("cannot stat pinned {label} directory: {e}"))?;
    if !meta.file_type().is_dir() || DirIdentity::from_meta(&meta) != expected {
        return Err(format!("{label} directory identity changed"));
    }
    Ok(())
}

fn verify_dir_path(
    components: &[CString],
    expected: DirIdentity,
    label: &str,
) -> Result<(), String> {
    let (_, actual) = pin_dir(components)?;
    if actual != expected {
        return Err(format!("{label} directory path changed"));
    }
    Ok(())
}

fn validate_file_meta(meta: &Metadata) -> Result<Identity, String> {
    if !meta.file_type().is_file() {
        return Err("source must be a regular file (links and special files rejected)".into());
    }
    if meta.nlink() != 1 {
        return Err("hard-linked files are rejected".into());
    }
    if meta.mode() & 0o111 != 0 {
        return Err("executable files are rejected".into());
    }
    Ok(Identity::from_meta(meta))
}

fn ensure_absent(dir: &File, name: &CStr) -> Result<(), String> {
    match open_at(Some(dir), name, O_PATH | O_NOFOLLOW | O_CLOEXEC) {
        Ok(_) => Err("destination already exists".into()),
        Err(e) if e.raw_os_error() == Some(ENOENT) => Ok(()),
        Err(e) => Err(format!("destination check failed: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::thread;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TempDir(PathBuf);

    impl TempDir {
        fn in_base(base: &Path, label: &str) -> Self {
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path = base.join(format!(
                "ask-transfer-{label}-{}-{n}-{ts}",
                std::process::id()
            ));

            fs::create_dir(&path).unwrap();
            Self(path)
        }

        fn new(label: &str) -> Self {
            Self::in_base(&std::env::temp_dir(), label)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn apply_and_undo_roundtrip() {
        let root = TempDir::new("roundtrip");
        let a = root.0.join("a");
        let b = root.0.join("b");
        fs::create_dir_all(&a).unwrap();
        fs::create_dir_all(&b).unwrap();
        let src = a.join("note.txt");
        let dst = b.join("moved.txt");
        fs::write(&src, b"hello ask").unwrap();

        let undo = Transfer::new(&src, &dst).unwrap().apply().unwrap();
        assert!(!src.exists());
        assert_eq!(fs::read(&dst).unwrap(), b"hello ask");

        let _redo = undo.apply().unwrap();
        assert!(!dst.exists());
        assert_eq!(fs::read(&src).unwrap(), b"hello ask");
    }

    #[test]
    fn rejects_overwrite_and_broken_symlink() {
        let root = TempDir::new("overwrite");
        let src = root.0.join("src.txt");
        let dst = root.0.join("dst.txt");
        let broken = root.0.join("broken.txt");
        fs::write(&src, b"a").unwrap();
        fs::write(&dst, b"b").unwrap();
        symlink(root.0.join("missing.txt"), &broken).unwrap();

        assert!(Transfer::new(&src, &dst).is_err());
        assert!(Transfer::new(&src, &broken).is_err());
    }

    #[test]
    fn rejects_symlinks_and_hardlinks() {
        let root = TempDir::new("links");
        let real_dir = root.0.join("real");
        let link_dir = root.0.join("linkdir");
        fs::create_dir(&real_dir).unwrap();
        symlink(&real_dir, &link_dir).unwrap();

        let file = real_dir.join("file.txt");
        let file_link = root.0.join("sym.txt");
        let hard = root.0.join("hard.txt");
        fs::write(&file, b"data").unwrap();
        symlink(&file, &file_link).unwrap();
        fs::hard_link(&file, &hard).unwrap();

        let dst = root.0.join("out.txt");
        assert!(Transfer::new(&file_link, &dst).is_err());
        assert!(Transfer::new(&link_dir.join("file.txt"), &dst).is_err());
        assert!(Transfer::new(&hard, &link_dir.join("out.txt")).is_err());
        assert!(Transfer::new(&file, &link_dir.join("out.txt")).is_err());
        assert!(Transfer::new(&file, &dst).is_err()); // nlink == 2
    }

    #[test]
    fn rejects_hidden_executable_and_bad_paths() {
        let root = TempDir::new("policy");
        let plain = root.0.join("plain.txt");
        let hidden = root.0.join(".hidden");
        let exec = root.0.join("run.sh");
        let dir = root.0.join("dir");
        fs::write(&plain, b"ok").unwrap();
        fs::write(&hidden, b"secret").unwrap();
        fs::write(&exec, b"#!/bin/sh\n").unwrap();
        fs::set_permissions(&exec, fs::Permissions::from_mode(0o755)).unwrap();
        fs::create_dir(&dir).unwrap();

        assert!(Transfer::new(&hidden, &root.0.join("out.txt")).is_err());
        assert!(Transfer::new(&plain, &root.0.join(".out")).is_err());
        assert!(Transfer::new(&exec, &root.0.join("out.sh")).is_err());
        assert!(Transfer::new(&dir, &root.0.join("out_dir")).is_err());
        assert!(Transfer::new(Path::new("rel.txt"), &root.0.join("out.txt")).is_err());
        assert!(Transfer::new(&root.0.join("a/../plain.txt"), &root.0.join("out.txt")).is_err());
        assert!(Transfer::new(&root.0.join("a/./plain.txt"), &root.0.join("out.txt")).is_err());
        assert!(Transfer::new(&root.0.join("plain.txt/"), &root.0.join("out.txt")).is_err());
        assert!(Transfer::new(&plain, &plain).is_err());
    }

    #[test]
    fn rejects_changed_identity_and_undo_tamper() {
        let root = TempDir::new("identity");
        let src = root.0.join("src.txt");
        let dst = root.0.join("dst.txt");
        let replacement = root.0.join("rep.txt");

        // Replaced inode.
        fs::write(&src, b"hello").unwrap();
        let tx = Transfer::new(&src, &dst).unwrap();
        fs::write(&replacement, b"hello").unwrap();
        fs::rename(&replacement, &src).unwrap();
        assert!(tx.apply().is_err());

        // Same inode, mode/ctime changed.
        let tx = Transfer::new(&src, &dst).unwrap();
        fs::set_permissions(&src, fs::Permissions::from_mode(0o640)).unwrap();
        assert!(tx.apply().is_err());

        // Same inode, size, and mode; ctime advances on overwrite.
        let tx = Transfer::new(&src, &dst).unwrap();
        thread::sleep(Duration::from_millis(25));
        fs::write(&src, b"world").unwrap();
        assert!(tx.apply().is_err());

        // Undo rejects tampered destination.
        let undo = Transfer::new(&src, &dst).unwrap().apply().unwrap();
        fs::set_permissions(&dst, fs::Permissions::from_mode(0o600)).unwrap();
        assert!(undo.apply().is_err());
    }

    #[test]
    fn rejects_swapped_parent_dir() {
        let root = TempDir::new("swapdir");
        let sub = root.0.join("sub");
        let moved = root.0.join("moved_sub");
        fs::create_dir(&sub).unwrap();
        let src = sub.join("file.txt");
        let dst = root.0.join("out.txt");
        fs::write(&src, b"data").unwrap();

        let tx = Transfer::new(&src, &dst).unwrap();
        fs::rename(&sub, &moved).unwrap();
        fs::create_dir(&sub).unwrap();
        assert!(tx.apply().is_err());
    }

    #[test]
    fn rejects_cross_device_when_available() {
        let tmp = std::env::temp_dir();
        let shm = Path::new("/dev/shm");
        if let (Ok(tm), Ok(sm)) = (fs::metadata(&tmp), fs::metadata(shm))
            && tm.dev() != sm.dev()
        {
            let a = TempDir::in_base(&tmp, "xdev-a");
            let b = TempDir::in_base(shm, "xdev-b");
            let src = a.0.join("file.txt");
            fs::write(&src, b"xdev").unwrap();
            let err = Transfer::new(&src, &b.0.join("out.txt")).err().unwrap();
            assert!(err.contains("cross-device"), "unexpected error: {err}");
        }
    }
}
