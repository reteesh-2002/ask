use crate::transfer::Transfer;
use std::{
    ffi::OsStr,
    fs::{self, File, OpenOptions},
    io::{self, Write},
    os::unix::{
        ffi::OsStrExt,
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawFd,
    },
    path::{Path, PathBuf},
};
pub struct Trash {
    transfer: Transfer,
    src: PathBuf,
    pub dst: PathBuf,
    info: Info,
}
struct Info {
    dir: File,
    path: PathBuf,
}
impl Info {
    fn pinned(&self) -> PathBuf {
        PathBuf::from(format!("/proc/self/fd/{}", self.dir.as_raw_fd()))
            .join(self.path.file_name().unwrap())
    }
    fn verify(&self) -> Result<(), String> {
        if fs::read_link(format!("/proc/self/fd/{}", self.dir.as_raw_fd()))
            .ok()
            .as_deref()
            != self.path.parent()
        {
            return Err("Trash location changed.".into());
        }
        Ok(())
    }
}
pub struct Restore {
    reverse: Transfer,
    info: Info,
    meta: File,
    content: String,
    pub src: PathBuf,
    pub dst: PathBuf,
}
impl Trash {
    pub fn new(src: &Path, base: &Path) -> Result<Self, String> {
        let files = base.join("files");
        let info = base.join("info");
        for path in [base, files.as_path(), info.as_path()] {
            let meta = fs::symlink_metadata(path)
                .map_err(|_| "Desktop Trash unavailable. File unchanged.")?;
            if !meta.is_dir()
                || meta.uid() != unsafe { libc::geteuid() }
                || meta.mode() & 0o022 != 0
                || path.canonicalize().ok().as_deref() != Some(path)
            {
                return Err("Unsafe Trash location.".into());
            }
        }
        let (dst, path) =
            allocate_entry(&files, &info, src.file_name().ok_or("Missing filename")?)?;
        let dir = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
            .open(info)
            .map_err(|e| e.to_string())?;
        Ok(Self {
            transfer: Transfer::new(src, &dst)?,
            src: src.to_owned(),
            dst,
            info: Info { dir, path },
        })
    }
    pub fn apply(self) -> Result<Restore, String> {
        self.info.verify()?;
        let content = format!(
            "[Trash Info]\nPath={}\nDeletionDate={}\n",
            percent_encode(self.src.as_os_str().as_bytes()),
            timestamp()?
        );
        let mut meta = OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(self.info.pinned())
            .map_err(|e| e.to_string())?;
        meta.write_all(content.as_bytes())
            .and_then(|_| meta.sync_all())
            .map_err(|e| e.to_string())?;
        let reverse = match self.transfer.apply() {
            Ok(reverse) => reverse,
            Err(e) => {
                if matches!(self.src.try_exists(), Ok(true))
                    && is_absent(&self.dst).unwrap_or(false)
                    && same(&meta, &self.info, &content)
                {
                    let _ = fs::remove_file(self.info.pinned());
                }
                return Err(e);
            }
        };
        if !same(&meta, &self.info, &content) {
            return Err(
                "Trash metadata verification failed. Inspect the displayed locations.".into(),
            );
        }
        Ok(Restore {
            reverse,
            info: self.info,
            meta,
            content,
            src: self.dst,
            dst: self.src,
        })
    }
}
fn same(file: &File, info: &Info, expected: &str) -> bool {
    info.verify().is_ok()
        && file
            .metadata()
            .ok()
            .zip(info.pinned().symlink_metadata().ok())
            .is_some_and(|(a, b)| {
                a.dev() == b.dev() && a.ino() == b.ino() && b.len() == expected.len() as u64
            })
        && fs::read_to_string(info.pinned()).ok().as_deref() == Some(expected)
}
impl Restore {
    pub fn apply(self) -> Result<(), String> {
        if !same(&self.meta, &self.info, &self.content) {
            return Err("Trash metadata changed. Restore refused.".into());
        }
        self.reverse.apply()?;
        if !same(&self.meta, &self.info, &self.content) {
            return Err("File restored. Trash metadata changed.".into());
        }
        fs::remove_file(self.info.pinned())
            .map_err(|_| "File restored. Could not clear Trash metadata.".into())
    }
}
fn timestamp() -> Result<String, String> {
    let mut t = std::mem::MaybeUninit::<libc::tm>::uninit();
    // localtime_r initializes the supplied structure on success.
    let t = unsafe {
        let now = libc::time(std::ptr::null_mut());
        if libc::localtime_r(&now, t.as_mut_ptr()).is_null() {
            return Err("Local clock unavailable.".into());
        }
        t.assume_init()
    };
    Ok(format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
        1900 + t.tm_year,
        1 + t.tm_mon,
        t.tm_mday,
        t.tm_hour,
        t.tm_min,
        t.tm_sec
    ))
}
fn allocate_entry(
    files_dir: &Path,
    info_dir: &Path,
    base_name: &OsStr,
) -> Result<(PathBuf, PathBuf), String> {
    for n in 0u64..10_000 {
        let mut name = base_name.to_os_string();
        if n > 0 {
            name.push(format!(".{n}"));
        }
        let dst = files_dir.join(&name);
        let mut info_name = name;
        info_name.push(".trashinfo");
        let info_path = info_dir.join(info_name);
        if is_absent(&dst)? && is_absent(&info_path)? {
            return Ok((dst, info_path));
        }
    }
    Err("could not allocate unique trash entry".to_string())
}

fn is_absent(path: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(false),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(true),
        Err(e) => Err(format!("cannot inspect {}: {e}", path.display())),
    }
}

fn percent_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(bytes.len());
    for &b in bytes {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                out.push(b as char);
            }
            _ => {
                out.push('%');
                out.push(HEX[(b >> 4) as usize] as char);
                out.push(HEX[(b & 0x0f) as usize] as char);
            }
        }
    }
    out
}

#[test]
fn recoverable_round_trip_and_conflicts() {
    let root = std::env::temp_dir().join(format!("ask-trash-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let p = root.join("résumé 2.txt");
    fs::write(&p, b"synthetic").unwrap();
    let base = root.join("Trash");
    assert!(Trash::new(&p, &base).is_err());
    fs::create_dir_all(base.join("info")).unwrap();
    fs::create_dir(base.join("files")).unwrap();
    drop(Trash::new(&p, &base).unwrap());
    assert!(p.exists());
    let r = Trash::new(&p, &base).unwrap().apply().unwrap();
    assert!(!p.exists() && r.src.exists() && r.content.contains("r%C3%A9sum%C3%A9%202.txt"));
    r.apply().unwrap();
    assert_eq!(fs::read(&p).unwrap(), b"synthetic");
    let r = Trash::new(&p, &base).unwrap().apply().unwrap();
    fs::write(&p, b"occupied").unwrap();
    assert!(r.apply().is_err());
    assert_eq!(fs::read(&p).unwrap(), b"occupied");
    assert_eq!(
        fs::read(base.join("files/résumé 2.txt")).unwrap(),
        b"synthetic"
    );
    fs::remove_dir_all(root).unwrap();
}
